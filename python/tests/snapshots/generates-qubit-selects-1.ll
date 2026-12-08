; ModuleID = 'hugr-qir'
source_filename = "hugr-qir"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@0 = private unnamed_addr constant [10 x i8] c"c0___BOOL\00", align 1
@1 = private unnamed_addr constant [10 x i8] c"c1___BOOL\00", align 1
@2 = private unnamed_addr constant [10 x i8] c"q0___BOOL\00", align 1
@3 = private unnamed_addr constant [10 x i8] c"q1___BOOL\00", align 1
@4 = private unnamed_addr constant [10 x i8] c"q2___BOOL\00", align 1
@5 = private unnamed_addr constant [10 x i8] c"q3___BOOL\00", align 1
@gen_name = private unnamed_addr constant [8 x i8] c"hugr-qir", section ",qir_generator"
@gen_version = private unnamed_addr constant [5 x i8] c"X.Y.Z", section ",qir_generator"

define void @__hugr__.guppy_example_mod.main.1() local_unnamed_addr #0 {
alloca_block:
  tail call void @__quantum__rt__initialize(ptr null)
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 5 to ptr), ptr null)
  %0 = tail call i1 @__quantum__rt__read_result(ptr null)
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 4 to ptr), ptr nonnull inttoptr (i64 1 to ptr))
  %1 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 1 to ptr))
  br i1 %0, label %alloca_block.dup325, label %alloca_block.dup327

alloca_block.dup325:                              ; preds = %alloca_block
  br i1 %1, label %alloca_block.dup331, label %alloca_block.dup339

alloca_block.dup339:                              ; preds = %alloca_block.dup325
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  %2 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  %3 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  %4 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  %5 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %__prepare_module_record_output_final

alloca_block.dup331:                              ; preds = %alloca_block.dup325
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr null)
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  %6 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  %7 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  %8 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  %9 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %__prepare_module_record_output_final

alloca_block.dup327:                              ; preds = %alloca_block
  br i1 %1, label %alloca_block.dup332, label %alloca_block.dup340

alloca_block.dup340:                              ; preds = %alloca_block.dup327
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  %10 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  %11 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  %12 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  %13 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %__prepare_module_record_output_final

alloca_block.dup332:                              ; preds = %alloca_block.dup327
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 1 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  %14 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  %15 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  %16 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  %17 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %__prepare_module_record_output_final

__prepare_module_record_output_final:             ; preds = %alloca_block.dup340, %alloca_block.dup339, %alloca_block.dup332, %alloca_block.dup331
  %phi.edge = phi i1 [ %5, %alloca_block.dup339 ], [ %13, %alloca_block.dup340 ], [ %9, %alloca_block.dup331 ], [ %17, %alloca_block.dup332 ]
  %phi.edge342 = phi i1 [ %4, %alloca_block.dup339 ], [ %12, %alloca_block.dup340 ], [ %8, %alloca_block.dup331 ], [ %16, %alloca_block.dup332 ]
  %phi.edge343 = phi i1 [ %3, %alloca_block.dup339 ], [ %11, %alloca_block.dup340 ], [ %7, %alloca_block.dup331 ], [ %15, %alloca_block.dup332 ]
  %phi.edge344 = phi i1 [ %2, %alloca_block.dup339 ], [ %10, %alloca_block.dup340 ], [ %6, %alloca_block.dup331 ], [ %14, %alloca_block.dup332 ]
  call void @__quantum__rt__bool_record_output(i1 %1, ptr @0)
  call void @__quantum__rt__bool_record_output(i1 %0, ptr @1)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge, ptr @2)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge342, ptr @3)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge343, ptr @4)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge344, ptr @5)
  ret void
}

declare void @__quantum__qis__mz__body(ptr, ptr writeonly) local_unnamed_addr #1

declare noundef i1 @__quantum__rt__read_result(ptr readonly) local_unnamed_addr

declare void @__quantum__qis__phasedx__body(double, double, ptr) local_unnamed_addr

declare void @__quantum__rt__bool_record_output(i1, ptr) local_unnamed_addr

declare void @__quantum__rt__initialize(ptr) local_unnamed_addr

attributes #0 = { "entry_point" "output_labeling_schema" "qir_profiles"="adaptive_profile" "required_num_qubits"="6" "required_num_results"="6" }
attributes #1 = { "irreversible" }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"qir_major_version", i32 1}
!1 = !{i32 7, !"qir_minor_version", i32 0}
!2 = !{i32 1, !"dynamic_qubit_management", i1 false}
!3 = !{i32 1, !"dynamic_result_management", i1 false}
