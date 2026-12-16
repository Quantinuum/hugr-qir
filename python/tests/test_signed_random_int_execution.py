from ctypes import CFUNCTYPE, c_bool, c_char_p, c_int64, c_uint32, c_void_p, cast
from typing import no_type_check

import pytest
from guppylang import guppy, qubit
from guppylang.std.builtins import output
from guppylang.std.qsystem.random import RNG
from guppylang.std.quantum import measure
from hugr_qir.hugr_to_qir import hugr_to_qir
from hugr_qir.output import OutputFormat
from llvmlite import binding as llvm


@guppy
@no_type_check
def record_signed_draw() -> None:
    rng = RNG(4)
    draw = rng.random_int()
    rng.discard()
    output("draw", draw)
    output("negative", int(draw < 0))
    output("quotient", draw // 3)
    output("remainder", draw % 3)
    q = qubit()
    output("measurement", int(measure(q).read()))


@pytest.mark.parametrize(
    ("draw_bits", "signed_draw"),
    [(0x7FFF_FFFF, 2**31 - 1), (0x8000_0000, -(2**31)), (0xFFFF_FFFF, -1)],
)
def test_signed_random_int_execution(draw_bits: int, signed_draw: int) -> None:
    qir = hugr_to_qir(
        record_signed_draw.compile(),
        target="native",
        output_format=OutputFormat.LLVM_IR,
    )
    assert isinstance(qir, str)
    llvm.initialize_native_target()
    llvm.initialize_native_asmprinter()
    machine = llvm.Target.from_default_triple().create_target_machine(jit=True)
    recorded: dict[bytes, int] = {}

    def record_output(value: int, tag: bytes) -> None:
        recorded[tag.removesuffix(b"___INT")] = value

    # Supply fixed RNG bits and capture the values emitted by the QIR runtime calls.
    callbacks = {
        "___random_seed": CFUNCTYPE(None, c_int64)(lambda _seed: None),
        "___random_int": CFUNCTYPE(c_uint32)(lambda: draw_bits),
        "__quantum__rt__initialize": CFUNCTYPE(None, c_void_p)(lambda _args: None),
        "__quantum__qis__mz__body": CFUNCTYPE(None, c_void_p, c_void_p)(
            lambda _qubit, _result: None
        ),
        "__quantum__rt__read_result": CFUNCTYPE(c_bool, c_void_p)(
            lambda _result: False
        ),
        "__quantum__rt__int_record_output": CFUNCTYPE(None, c_int64, c_char_p)(
            record_output
        ),
    }
    with llvm.parse_assembly(qir) as module:
        # Windows MCJIT uses ELF even though native QIR has a COFF data layout.
        module.triple = machine.triple
        module.data_layout = str(machine.target_data)
        (entrypoint,) = (f.name for f in module.functions if not f.is_declaration)
        with llvm.create_mcjit_compiler(module, machine) as engine:
            for name, callback in callbacks.items():
                address = cast(callback, c_void_p).value
                assert address is not None
                engine.add_global_mapping(module.get_function(name), address)
            engine.finalize_object()
            CFUNCTYPE(None)(engine.get_function_address(entrypoint))()

    assert recorded == {
        b"draw": signed_draw,
        b"negative": int(signed_draw < 0),
        b"quotient": signed_draw // 3,
        b"remainder": signed_draw % 3,
        b"measurement": 0,
    }
