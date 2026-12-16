//! LLVM lowering implementations for the "tket.qsystem.random" extension.

use tket::hugr::{self, llvm::inkwell};

use anyhow::{Result, anyhow};
use hugr::llvm::custom::CodegenExtension;
use hugr::llvm::emit::EmitOpArgs;
use hugr::llvm::emit::func::EmitFuncContext;
use inkwell::attributes::AttributeLoc;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::types::{BasicTypeEnum, IntType, VoidType};
use inkwell::values::{BasicValueEnum, FunctionValue};
use tket::hugr::ops::ExtensionOp;
use tket::hugr::{HugrView, Node};
use tket_qsystem::extension::random::{self, CONTEXT_TYPE_NAME, RandomOp};

use crate::compilation_error::CompilationError;

/// Codegen extension for `tket.qsystem.random` extension.
pub(crate) struct RandomCodegenExtension;

impl CodegenExtension for RandomCodegenExtension {
    fn add_extension<'a, H: HugrView<Node = Node> + 'a>(
        self,
        builder: tket::hugr::llvm::CodegenExtsBuilder<'a, H>,
    ) -> tket::hugr::llvm::CodegenExtsBuilder<'a, H>
    where
        Self: 'a,
    {
        builder
            .custom_type(
                (random::EXTENSION_ID, CONTEXT_TYPE_NAME.to_owned()),
                |session, _| Ok(rng_context_type(session.iw_context())),
            )
            .simple_extension_op(|context, args, op| {
                // TODO: Remove this and update the examples/docs once RandomAdvance is supported on hardware
                if matches!(op, RandomOp::RandomAdvance) {
                    return Err(CompilationError::new(
                        "Unsupported random operation: RandomAdvance",
                    )
                    .into());
                }
                RandomEmitter(context).emit(args, op)
            })
    }
}

fn rng_context_type(context: &Context) -> BasicTypeEnum<'_> {
    context.struct_type(&[], false).into()
}

/// Lower the `tket.qsystem.random` extension.
struct RandomEmitter<'c, 'd, 'e, H: HugrView<Node = Node>>(&'d mut EmitFuncContext<'c, 'e, H>);

impl<'c, H: HugrView<Node = Node>> RandomEmitter<'c, '_, '_, H> {
    fn iw_context(&self) -> &'c Context {
        self.0.typing_session().iw_context()
    }

    fn void_type(&self) -> VoidType<'c> {
        self.iw_context().void_type()
    }

    fn i32_type(&self) -> IntType<'c> {
        self.iw_context().i32_type()
    }

    fn i64_type(&self) -> IntType<'c> {
        self.iw_context().i64_type()
    }

    fn bool_type(&self) -> IntType<'c> {
        self.iw_context().bool_type()
    }

    fn rng_context(&self) -> BasicValueEnum<'c> {
        self.iw_context().const_struct(&[], false).into()
    }

    fn builder(&self) -> &Builder<'c> {
        self.0.builder()
    }

    fn mark_return_noundef(&self, function: FunctionValue<'c>) -> Result<()> {
        function.add_attribute(
            AttributeLoc::Return,
            super::qir_enum_attribute(self.iw_context(), "noundef")?,
        );
        Ok(())
    }

    /// Helper function to `emit` an RNG operation.
    fn emit_op(
        &self,
        args: EmitOpArgs<'c, '_, ExtensionOp, H>,
        name: &str,
        func: FunctionValue<'c>,
        input_indices: &[usize],
    ) -> Result<()> {
        let inputs: Vec<_> = input_indices.iter().map(|&i| args.inputs[i]).collect();
        let result = self
            .builder()
            .build_call(
                func,
                &inputs.iter().map(|&v| v.into()).collect::<Vec<_>>(),
                name,
            )?
            .try_as_basic_value()
            .unwrap_basic();
        args.outputs
            .finish(self.builder(), [result, self.rng_context()])
    }

    /// Function to help lower the `tket.qsystem.random` extension.
    ///
    /// H2's RandomInt returns all 32 random bits as an unsigned value.
    /// RandomIntBounded accepts an unsigned bound up to 2^32 - 1 and returns
    /// a value strictly below it. Neither result is restricted to signed i32;
    /// widening must use zero extension rather than a nonnegative i32 range hint.
    ///
    /// Guppy currently narrows the bound as a signed i32: positive bounds above
    /// 2^31 - 1 panic, but negative bounds pass and H2 interprets their bit patterns
    /// as unsigned (e.g. -1 becomes 2^32 - 1). This frontend/runtime discrepancy
    /// is preserved here; supporting large positive bounds requires a Guppy fix.
    fn emit(&self, args: EmitOpArgs<'c, '_, ExtensionOp, H>, op: RandomOp) -> Result<()> {
        match op {
            RandomOp::RandomInt => {
                let fn_random_int = self
                    .0
                    .get_extern_func("___random_int", self.i32_type().fn_type(&[], false))?;
                self.mark_return_noundef(fn_random_int)?;
                self.emit_op(args, "rint", fn_random_int, &[])
            }
            RandomOp::RandomIntBounded => {
                let fn_random_int_bounded = self.0.get_extern_func(
                    "___random_int_bounded",
                    self.i32_type().fn_type(&[self.i32_type().into()], false),
                )?;
                self.mark_return_noundef(fn_random_int_bounded)?;
                self.emit_op(args, "rintb", fn_random_int_bounded, &[1])
            }
            RandomOp::RandomAdvance => {
                let fn_random_advance = self.0.get_extern_func(
                    "___random_advance",
                    self.void_type().fn_type(&[self.i64_type().into()], false),
                )?;
                let [ctx, delta] = args
                    .inputs
                    .try_into()
                    .map_err(|_| anyhow!("RandomAdvance expects a context and delta argument"))?;
                self.builder()
                    .build_call(fn_random_advance, &[delta.into()], "radv")?;
                args.outputs.finish(self.builder(), [ctx])
            }
            RandomOp::NewRNGContext => {
                let fn_random_seed = self.0.get_extern_func(
                    "___random_seed",
                    self.iw_context()
                        .void_type()
                        .fn_type(&[self.i64_type().into()], false),
                )?;
                let [seed] = args
                    .inputs
                    .try_into()
                    .map_err(|_| anyhow!("NewRNGContext expects a seed argument"))?;
                self.builder()
                    .build_call(fn_random_seed, &[seed.into()], "rseed")?;
                args.outputs.finish(
                    self.builder(),
                    [self.bool_type().const_int(1, false).into()],
                )
            }
            RandomOp::DeleteRNGContext => args.outputs.finish(self.builder(), []),
            _ => Err(CompilationError::new(format!("Unsupported random operation: {op:?}")).into()),
        }
    }
}

#[cfg(test)]
mod test {
    use hugr::extension::simple_op::MakeRegisteredOp;
    use hugr::llvm::check_emission;
    use hugr::llvm::emit::test::{Emission, TEST_EMIT_DEBUG};
    use hugr::llvm::test::TestContext;
    use hugr::llvm::test::llvm_ctx;
    use hugr::llvm::test::single_op_hugr;
    use hugr::llvm::utils::fat::FatExt;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::random_int(1, RandomOp::RandomInt)]
    #[case::random_int_bounded(3, RandomOp::RandomIntBounded)]
    #[case::new_rng_context(4, RandomOp::NewRNGContext)]
    #[case::delete_rng_context(5, RandomOp::DeleteRNGContext)]
    fn emit_random_codegen(
        #[case] _i: i32,
        #[with(_i)] mut llvm_ctx: TestContext,
        #[case] op: RandomOp,
    ) {
        let _guard = crate::test::LLVM_TEST_LOCK.lock().unwrap();
        llvm_ctx.add_extensions(|ceb| {
            ceb.add_extension(RandomCodegenExtension)
                .add_default_int_extensions()
                .add_float_extensions()
                .add_logic_extensions()
        });
        let ext_op = op.to_extension_op().unwrap().into();
        let mut hugr = single_op_hugr(ext_op);
        check_emission!(hugr, llvm_ctx);
    }

    #[rstest]
    fn rejects_random_advance(mut llvm_ctx: TestContext) {
        let _guard = crate::test::LLVM_TEST_LOCK.lock().unwrap();
        llvm_ctx.add_extensions(|ceb| {
            ceb.add_extension(RandomCodegenExtension)
                .add_default_int_extensions()
                .add_float_extensions()
                .add_logic_extensions()
        });
        let hugr = single_op_hugr(RandomOp::RandomAdvance.to_extension_op().unwrap().into());
        let error = Emission::emit_hugr(
            hugr.fat_root().unwrap(),
            llvm_ctx.get_emit_hugr(),
            TEST_EMIT_DEBUG,
        )
        .err()
        .unwrap();
        assert_eq!(
            error
                .downcast_ref::<CompilationError>()
                .unwrap()
                .to_string(),
            "Unsupported random operation: RandomAdvance"
        );
    }
}
