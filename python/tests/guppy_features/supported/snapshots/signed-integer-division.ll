; ModuleID = 'hugr-qir'
source_filename = "hugr-qir"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@0 = private unnamed_addr constant [24 x i8] c"quotient_positive___INT\00", align 1
@1 = private unnamed_addr constant [25 x i8] c"remainder_positive___INT\00", align 1
@2 = private unnamed_addr constant [9 x i8] c"q___BOOL\00", align 1
@gen_name = private unnamed_addr constant [8 x i8] c"hugr-qir", section ",qir_generator"
@gen_version = private unnamed_addr constant [5 x i8] c"X.Y.Z", section ",qir_generator"

define void @__hugr__.guppy_example_mod.main.1() local_unnamed_addr #0 {
alloca_block:
  tail call void @__quantum__rt__initialize(ptr null)
  %shot = tail call i64 @___get_current_shot()
  %0 = add nsw i64 %shot, -5
  %shifted.neg = ashr i64 %0, 63
  %1 = xor i64 %shifted.neg, %0
  %shifted = lshr i64 %0, 63
  %2 = add nsw i64 %1, %shifted
  %3 = shl nuw nsw i64 %shifted, 1
  %4 = sub nsw i64 1, %3
  %quotient = udiv i64 %2, 3
  %.neg = mul i64 %quotient, -3
  %remainder.decomposed = add i64 %.neg, %2
  %5 = mul nsw i64 %quotient, %4
  %.not = icmp eq i64 %remainder.decomposed, 0
  %6 = select i1 %.not, i64 0, i64 %shifted
  %7 = sub nsw i64 %5, %6
  tail call void @__quantum__rt__int_record_output(i64 %7, ptr nonnull @0)
  %8 = shl nuw nsw i64 %remainder.decomposed, 1
  %9 = sub nsw i64 3, %8
  %10 = mul nuw nsw i64 %6, %9
  %11 = add nsw i64 %10, %remainder.decomposed
  tail call void @__quantum__rt__int_record_output(i64 %11, ptr nonnull @1)
  tail call void @__quantum__qis__mz__body(ptr null, ptr null)
  %12 = tail call i1 @__quantum__rt__read_result(ptr null)
  tail call void @__quantum__rt__bool_record_output(i1 %12, ptr nonnull @2)
  ret void
}

declare noundef range(i64 0, 4294967296) i64 @___get_current_shot() local_unnamed_addr

declare void @__quantum__rt__int_record_output(i64, ptr) local_unnamed_addr

declare void @__quantum__qis__mz__body(ptr, ptr writeonly) local_unnamed_addr #1

declare noundef i1 @__quantum__rt__read_result(ptr readonly) local_unnamed_addr

declare void @__quantum__rt__bool_record_output(i1, ptr) local_unnamed_addr

declare void @__quantum__rt__initialize(ptr) local_unnamed_addr

attributes #0 = { "entry_point" "output_labeling_schema" "qir_profiles"="adaptive_profile" "required_num_qubits"="1" "required_num_results"="1" }
attributes #1 = { "irreversible" }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"qir_major_version", i32 1}
!1 = !{i32 7, !"qir_minor_version", i32 0}
!2 = !{i32 1, !"dynamic_qubit_management", i1 false}
!3 = !{i32 1, !"dynamic_result_management", i1 false}
