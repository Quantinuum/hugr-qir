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
@6 = private unnamed_addr constant [14 x i8] c"c0 + c1___INT\00", align 1
@7 = private unnamed_addr constant [24 x i8] c"2nd result as int___INT\00", align 1
@8 = private unnamed_addr constant [10 x i8] c"q4___BOOL\00", align 1
@9 = private unnamed_addr constant [10 x i8] c"q5___BOOL\00", align 1
@gen_name = private unnamed_addr constant [8 x i8] c"hugr-qir", section ",qir_generator"
@gen_version = private unnamed_addr constant [5 x i8] c"X.Y.Z", section ",qir_generator"

define void @__hugr__.guppy_example_mod.main.1() local_unnamed_addr #0 {
alloca_block:
  tail call void @__quantum__rt__initialize(ptr null)
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 4 to ptr), ptr null)
  %0 = tail call i1 @__quantum__rt__read_result(ptr null)
  tail call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr nonnull inttoptr (i64 5 to ptr))
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 5 to ptr), ptr nonnull inttoptr (i64 1 to ptr))
  %1 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 1 to ptr))
  %"41_2.0" = zext i1 %0 to i64
  %2 = select i1 %0, i64 2, i64 1
  %"57_2.0" = select i1 %1, i64 %2, i64 %"41_2.0"
  br i1 %1, label %alloca_block.dup984, label %alloca_block.dup986

alloca_block.dup984:                              ; preds = %alloca_block
  br i1 %0, label %alloca_block.dup990, label %alloca_block.dup1002

alloca_block.dup1002:                             ; preds = %alloca_block.dup984
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 3 to ptr))
  %3 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 2 to ptr))
  %4 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 1 to ptr))
  %5 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr null)
  %6 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %bb0

alloca_block.dup990:                              ; preds = %alloca_block.dup984
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr null)
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 3 to ptr))
  %7 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 2 to ptr))
  %8 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 1 to ptr))
  %9 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr null)
  %10 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %bb

alloca_block.dup986:                              ; preds = %alloca_block
  br i1 %0, label %alloca_block.dup991, label %alloca_block.dup1003

alloca_block.dup1003:                             ; preds = %alloca_block.dup986
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 3 to ptr))
  %11 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 2 to ptr))
  %12 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 1 to ptr))
  %13 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr null)
  %14 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %bb0

alloca_block.dup991:                              ; preds = %alloca_block.dup986
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 1 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 3 to ptr), ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 3 to ptr))
  %15 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 2 to ptr), ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 2 to ptr))
  %16 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr inttoptr (i64 1 to ptr), ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr inttoptr (i64 1 to ptr))
  %17 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr null, ptr inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr null)
  %18 = call i1 @__quantum__rt__read_result(ptr inttoptr (i64 5 to ptr))
  br label %bb

bb:                                               ; preds = %alloca_block.dup991, %alloca_block.dup990
  %phi.edge1008 = phi i1 [ %10, %alloca_block.dup990 ], [ %18, %alloca_block.dup991 ]
  %phi.edge1009 = phi i1 [ %9, %alloca_block.dup990 ], [ %17, %alloca_block.dup991 ]
  %phi.edge1010 = phi i1 [ %8, %alloca_block.dup990 ], [ %16, %alloca_block.dup991 ]
  %phi.edge1011 = phi i1 [ %7, %alloca_block.dup990 ], [ %15, %alloca_block.dup991 ]
  tail call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr null)
  br label %bb0

bb0:                                              ; preds = %alloca_block.dup1003, %alloca_block.dup1002, %bb
  %phi.edge = phi i1 [ %phi.edge1008, %bb ], [ %6, %alloca_block.dup1002 ], [ %14, %alloca_block.dup1003 ]
  %phi.edge1005 = phi i1 [ %phi.edge1009, %bb ], [ %5, %alloca_block.dup1002 ], [ %13, %alloca_block.dup1003 ]
  %phi.edge1006 = phi i1 [ %phi.edge1010, %bb ], [ %4, %alloca_block.dup1002 ], [ %12, %alloca_block.dup1003 ]
  %phi.edge1007 = phi i1 [ %phi.edge1011, %bb ], [ %3, %alloca_block.dup1002 ], [ %11, %alloca_block.dup1003 ]
  br i1 %1, label %bb1, label %cond_527_case_1

bb1:                                              ; preds = %bb0
  %phi.calluser.edge974 = phi i1 [ %phi.edge, %bb0 ]
  %phi.calluser.edge962 = phi i1 [ %phi.edge1005, %bb0 ]
  %phi.calluser.edge950 = phi i1 [ %phi.edge1006, %bb0 ]
  %phi.calluser.edge938 = phi i1 [ %phi.edge1007, %bb0 ]
  tail call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr nonnull inttoptr (i64 1 to ptr))
  br label %cond_527_case_1

cond_527_case_1:                                  ; preds = %bb0, %bb1
  %phi.calluser.edge971 = phi i1 [ %phi.edge, %bb0 ], [ %phi.calluser.edge974, %bb1 ]
  %phi.calluser.edge959 = phi i1 [ %phi.edge1005, %bb0 ], [ %phi.calluser.edge962, %bb1 ]
  %phi.calluser.edge947 = phi i1 [ %phi.edge1006, %bb0 ], [ %phi.calluser.edge950, %bb1 ]
  %phi.calluser.edge935 = phi i1 [ %phi.edge1007, %bb0 ], [ %phi.calluser.edge938, %bb1 ]
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 3 to ptr), ptr nonnull inttoptr (i64 6 to ptr))
  %19 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 6 to ptr))
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 2 to ptr), ptr nonnull inttoptr (i64 7 to ptr))
  %20 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 7 to ptr))
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 1 to ptr), ptr nonnull inttoptr (i64 8 to ptr))
  %21 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 8 to ptr))
  tail call void @__quantum__qis__mz__body(ptr null, ptr nonnull inttoptr (i64 9 to ptr))
  %22 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 9 to ptr))
  %. = zext i1 %19 to i64
  %"0617.0" = select i1 %20, i64 2, i64 0
  %"0631.0" = zext i1 %20 to i64
  %23 = add nuw nsw i64 %"57_2.0", %"0631.0"
  %"0650.0" = select i1 %21, i64 4, i64 0
  %"0665.0" = select i1 %22, i64 8, i64 0
  %24 = or disjoint i64 %"0617.0", %.
  %25 = or disjoint i64 %24, %"0650.0"
  %26 = or disjoint i64 %25, %"0665.0"
  %Pivot927 = icmp slt i64 %23, 1
  br i1 %Pivot927, label %.sink.split.dup1013, label %NodeBlock

.sink.split.dup1013:                              ; preds = %cond_527_case_1
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 6 to ptr))
  br label %bb2

NodeBlock:                                        ; preds = %cond_527_case_1
  %phi.calluser.edge969 = phi i1 [ %phi.calluser.edge971, %cond_527_case_1 ]
  %phi.calluser.edge957 = phi i1 [ %phi.calluser.edge959, %cond_527_case_1 ]
  %phi.calluser.edge945 = phi i1 [ %phi.calluser.edge947, %cond_527_case_1 ]
  %phi.calluser.edge933 = phi i1 [ %phi.calluser.edge935, %cond_527_case_1 ]
  %Pivot = icmp slt i64 %23, 2
  br i1 %Pivot, label %.sink.split.dup1012, label %LeafBlock

LeafBlock:                                        ; preds = %NodeBlock
  %phi.calluser.edge968 = phi i1 [ %phi.calluser.edge969, %NodeBlock ]
  %phi.calluser.edge956 = phi i1 [ %phi.calluser.edge957, %NodeBlock ]
  %phi.calluser.edge944 = phi i1 [ %phi.calluser.edge945, %NodeBlock ]
  %phi.calluser.edge932 = phi i1 [ %phi.calluser.edge933, %NodeBlock ]
  %SwitchLeaf = icmp eq i64 %23, 2
  br i1 %SwitchLeaf, label %.sink.split.dup, label %bb2

.sink.split.dup:                                  ; preds = %LeafBlock
  %phi.calluser.edge967 = phi i1 [ %phi.calluser.edge968, %LeafBlock ]
  %phi.calluser.edge955 = phi i1 [ %phi.calluser.edge956, %LeafBlock ]
  %phi.calluser.edge943 = phi i1 [ %phi.calluser.edge944, %LeafBlock ]
  %phi.calluser.edge931 = phi i1 [ %phi.calluser.edge932, %LeafBlock ]
  tail call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr nonnull inttoptr (i64 7 to ptr))
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 6 to ptr))
  br label %bb2

.sink.split.dup1012:                              ; preds = %NodeBlock
  %phi.calluser.edge975 = phi i1 [ %phi.calluser.edge969, %NodeBlock ]
  %phi.calluser.edge963 = phi i1 [ %phi.calluser.edge957, %NodeBlock ]
  %phi.calluser.edge951 = phi i1 [ %phi.calluser.edge945, %NodeBlock ]
  %phi.calluser.edge939 = phi i1 [ %phi.calluser.edge933, %NodeBlock ]
  call void @__quantum__qis__phasedx__body(double 0x400921FB54442D18, double 0.000000e+00, ptr inttoptr (i64 7 to ptr))
  br label %bb2

bb2:                                              ; preds = %.sink.split.dup1013, %.sink.split.dup1012, %.sink.split.dup, %LeafBlock
  %phi.edge1014 = phi i1 [ %phi.calluser.edge967, %.sink.split.dup ], [ %phi.calluser.edge975, %.sink.split.dup1012 ], [ %phi.calluser.edge971, %.sink.split.dup1013 ], [ %phi.calluser.edge968, %LeafBlock ]
  %phi.edge1015 = phi i1 [ %phi.calluser.edge955, %.sink.split.dup ], [ %phi.calluser.edge963, %.sink.split.dup1012 ], [ %phi.calluser.edge959, %.sink.split.dup1013 ], [ %phi.calluser.edge956, %LeafBlock ]
  %phi.edge1016 = phi i1 [ %phi.calluser.edge943, %.sink.split.dup ], [ %phi.calluser.edge951, %.sink.split.dup1012 ], [ %phi.calluser.edge947, %.sink.split.dup1013 ], [ %phi.calluser.edge944, %LeafBlock ]
  %phi.edge1017 = phi i1 [ %phi.calluser.edge931, %.sink.split.dup ], [ %phi.calluser.edge939, %.sink.split.dup1012 ], [ %phi.calluser.edge935, %.sink.split.dup1013 ], [ %phi.calluser.edge932, %LeafBlock ]
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 7 to ptr), ptr nonnull inttoptr (i64 10 to ptr))
  %27 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 10 to ptr))
  tail call void @__quantum__qis__mz__body(ptr nonnull inttoptr (i64 6 to ptr), ptr nonnull inttoptr (i64 11 to ptr))
  %28 = tail call i1 @__quantum__rt__read_result(ptr nonnull inttoptr (i64 11 to ptr))
  br label %__prepare_module_record_output_final

__prepare_module_record_output_final:             ; preds = %bb2
  call void @__quantum__rt__bool_record_output(i1 %0, ptr @0)
  call void @__quantum__rt__bool_record_output(i1 %1, ptr @1)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge1014, ptr @2)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge1015, ptr @3)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge1016, ptr @4)
  call void @__quantum__rt__bool_record_output(i1 %phi.edge1017, ptr @5)
  call void @__quantum__rt__int_record_output(i64 %"57_2.0", ptr @6)
  call void @__quantum__rt__int_record_output(i64 %26, ptr @7)
  call void @__quantum__rt__bool_record_output(i1 %28, ptr @8)
  call void @__quantum__rt__bool_record_output(i1 %27, ptr @9)
  ret void
}

declare void @__quantum__qis__mz__body(ptr, ptr writeonly) local_unnamed_addr #1

declare noundef i1 @__quantum__rt__read_result(ptr readonly) local_unnamed_addr

declare void @__quantum__qis__phasedx__body(double, double, ptr) local_unnamed_addr

declare void @__quantum__rt__bool_record_output(i1, ptr) local_unnamed_addr

declare void @__quantum__qis__reset__body(ptr) local_unnamed_addr

declare void @__quantum__rt__int_record_output(i64, ptr) local_unnamed_addr

declare void @__quantum__rt__initialize(ptr) local_unnamed_addr

attributes #0 = { "entry_point" "output_labeling_schema" "qir_profiles"="adaptive_profile" "required_num_qubits"="8" "required_num_results"="12" }
attributes #1 = { "irreversible" }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"qir_major_version", i32 1}
!1 = !{i32 7, !"qir_minor_version", i32 0}
!2 = !{i32 1, !"dynamic_qubit_management", i1 false}
!3 = !{i32 1, !"dynamic_result_management", i1 false}
