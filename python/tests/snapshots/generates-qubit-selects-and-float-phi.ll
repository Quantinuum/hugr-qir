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
@10 = private unnamed_addr constant [10 x i8] c"q6___BOOL\00", align 1
@gen_name = private unnamed_addr constant [8 x i8] c"hugr-qir", section ",qir_generator"
@gen_version = private unnamed_addr constant [5 x i8] c"X.Y.Z", section ",qir_generator"

define void @__hugr__.guppy_example_mod.main.1() local_unnamed_addr #0 {
alloca_block:
  tail call void @__quantum__rt__initialize(ptr noundef null)
  tail call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 4 to ptr), ptr noundef null)
  %0 = tail call i1 @__quantum__rt__read_result(ptr noundef null)
  tail call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 5 to ptr))
  tail call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 5 to ptr), ptr noundef nonnull inttoptr (i64 1 to ptr))
  %1 = tail call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 1 to ptr))
  %"48_2.0" = zext i1 %0 to i64
  %2 = select i1 %0, i64 2, i64 1
  %"70_2.0" = select i1 %1, i64 %2, i64 %"48_2.0"
  br i1 %1, label %alloca_block.dup1108, label %alloca_block.dup1110

alloca_block.dup1108:                             ; preds = %alloca_block
  br i1 %0, label %alloca_block.dup1114, label %alloca_block.dup1126

alloca_block.dup1126:                             ; preds = %alloca_block.dup1108
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 3 to ptr))
  %3 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 2 to ptr))
  %4 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 1 to ptr))
  %5 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef null)
  %6 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 5 to ptr))
  br label %bb0

alloca_block.dup1114:                             ; preds = %alloca_block.dup1108
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef null)
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 3 to ptr))
  %7 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 2 to ptr))
  %8 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 1 to ptr))
  %9 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef null)
  %10 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 5 to ptr))
  br label %bb

alloca_block.dup1110:                             ; preds = %alloca_block
  br i1 %0, label %alloca_block.dup1115, label %alloca_block.dup1127

alloca_block.dup1127:                             ; preds = %alloca_block.dup1110
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 3 to ptr))
  %11 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 2 to ptr))
  %12 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 1 to ptr))
  %13 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef null)
  %14 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 5 to ptr))
  br label %bb0

alloca_block.dup1115:                             ; preds = %alloca_block.dup1110
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 1 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 3 to ptr))
  %15 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 2 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 2 to ptr))
  %16 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 3 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef nonnull inttoptr (i64 1 to ptr))
  %17 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 4 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 5 to ptr))
  call void @__quantum__qis__reset__body(ptr noundef null)
  %18 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 5 to ptr))
  br label %bb

bb:                                               ; preds = %alloca_block.dup1115, %alloca_block.dup1114
  %phi.edge1132 = phi i1 [ %10, %alloca_block.dup1114 ], [ %18, %alloca_block.dup1115 ]
  %phi.edge1133 = phi i1 [ %9, %alloca_block.dup1114 ], [ %17, %alloca_block.dup1115 ]
  %phi.edge1134 = phi i1 [ %8, %alloca_block.dup1114 ], [ %16, %alloca_block.dup1115 ]
  %phi.edge1135 = phi i1 [ %7, %alloca_block.dup1114 ], [ %15, %alloca_block.dup1115 ]
  tail call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef null)
  br label %bb0

bb0:                                              ; preds = %alloca_block.dup1127, %alloca_block.dup1126, %bb
  %phi.edge = phi i1 [ %phi.edge1132, %bb ], [ %6, %alloca_block.dup1126 ], [ %14, %alloca_block.dup1127 ]
  %phi.edge1129 = phi i1 [ %phi.edge1133, %bb ], [ %5, %alloca_block.dup1126 ], [ %13, %alloca_block.dup1127 ]
  %phi.edge1130 = phi i1 [ %phi.edge1134, %bb ], [ %4, %alloca_block.dup1126 ], [ %12, %alloca_block.dup1127 ]
  %phi.edge1131 = phi i1 [ %phi.edge1135, %bb ], [ %3, %alloca_block.dup1126 ], [ %11, %alloca_block.dup1127 ]
  br i1 %1, label %bb1, label %cond_592_case_1.dup

cond_592_case_1.dup:                              ; preds = %bb0
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 6 to ptr))
  %19 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 6 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 7 to ptr))
  %20 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 7 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 8 to ptr))
  %21 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 9 to ptr))
  %22 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 9 to ptr))
  %.1142 = zext i1 %19 to i64
  %"0687.01143" = select i1 %20, i64 2, i64 0
  %"0701.01144" = zext i1 %20 to i64
  %23 = add nuw nsw i64 %"70_2.0", %"0701.01144"
  %"0720.01145" = select i1 %21, i64 4, i64 0
  %"0735.01146" = select i1 %22, i64 8, i64 0
  %24 = or disjoint i64 %"0687.01143", %.1142
  %25 = or disjoint i64 %24, %"0720.01145"
  %26 = or disjoint i64 %25, %"0735.01146"
  %Pivot10511147 = icmp eq i64 %23, 0
  br i1 %Pivot10511147, label %.sink.split.dup1179, label %NodeBlock.dup

NodeBlock.dup:                                    ; preds = %cond_592_case_1.dup
  %Pivot1187 = icmp eq i64 %23, 1
  br i1 %Pivot1187, label %.sink.split.dup, label %LeafBlock.dup

.sink.split.dup:                                  ; preds = %NodeBlock.dup
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 7 to ptr))
  br label %cond_443_case_1.dup

cond_443_case_1.dup:                              ; preds = %.sink.split.dup
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %27 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %28 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FEE28C731EB6950, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %29 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

LeafBlock.dup:                                    ; preds = %NodeBlock.dup
  %SwitchLeaf1203 = icmp eq i64 %23, 2
  br i1 %SwitchLeaf1203, label %.sink.split.dup1218, label %cond_443_case_1.dup1238

cond_443_case_1.dup1238:                          ; preds = %LeafBlock.dup
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %30 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %31 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FEE28C731EB6950, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %32 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

.sink.split.dup1218:                              ; preds = %LeafBlock.dup
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 7 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 6 to ptr))
  br label %cond_443_case_1.dup1235

cond_443_case_1.dup1235:                          ; preds = %.sink.split.dup1218
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %33 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %34 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FEE28C731EB6950, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %35 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

.sink.split.dup1179:                              ; preds = %cond_592_case_1.dup
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 6 to ptr))
  br label %cond_443_case_1.dup1233

cond_443_case_1.dup1233:                          ; preds = %.sink.split.dup1179
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %36 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %37 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FEE28C731EB6950, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %38 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

bb1:                                              ; preds = %bb0
  tail call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 1 to ptr))
  br label %cond_592_case_1.dup1148

cond_592_case_1.dup1148:                          ; preds = %bb1
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 3 to ptr), ptr noundef nonnull inttoptr (i64 6 to ptr))
  %39 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 6 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 2 to ptr), ptr noundef nonnull inttoptr (i64 7 to ptr))
  %40 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 7 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 1 to ptr), ptr noundef nonnull inttoptr (i64 8 to ptr))
  %41 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef null, ptr noundef nonnull inttoptr (i64 9 to ptr))
  %42 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 9 to ptr))
  %.1149 = zext i1 %39 to i64
  %"0687.01150" = select i1 %40, i64 2, i64 0
  %"0701.01151" = zext i1 %40 to i64
  %43 = add nuw nsw i64 %"70_2.0", %"0701.01151"
  %"0720.01152" = select i1 %41, i64 4, i64 0
  %"0735.01153" = select i1 %42, i64 8, i64 0
  %44 = or disjoint i64 %"0687.01150", %.1149
  %45 = or disjoint i64 %44, %"0720.01152"
  %46 = or disjoint i64 %45, %"0735.01153"
  %Pivot10511154 = icmp eq i64 %43, 0
  br i1 %Pivot10511154, label %.sink.split.dup1180, label %NodeBlock.dup1188

NodeBlock.dup1188:                                ; preds = %cond_592_case_1.dup1148
  %Pivot1189 = icmp eq i64 %43, 1
  br i1 %Pivot1189, label %.sink.split.dup1226, label %LeafBlock.dup1204

.sink.split.dup1226:                              ; preds = %NodeBlock.dup1188
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 7 to ptr))
  br label %cond_443_case_1.dup1237

cond_443_case_1.dup1237:                          ; preds = %.sink.split.dup1226
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %47 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %48 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FE41B2F769CF0E0, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %49 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

LeafBlock.dup1204:                                ; preds = %NodeBlock.dup1188
  %SwitchLeaf1205 = icmp eq i64 %43, 2
  br i1 %SwitchLeaf1205, label %.sink.split.dup1219, label %cond_443_case_1.dup1239

cond_443_case_1.dup1239:                          ; preds = %LeafBlock.dup1204
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %50 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %51 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FE41B2F769CF0E0, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %52 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

.sink.split.dup1219:                              ; preds = %LeafBlock.dup1204
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 7 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 6 to ptr))
  br label %cond_443_case_1.dup1236

cond_443_case_1.dup1236:                          ; preds = %.sink.split.dup1219
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %53 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %54 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FE41B2F769CF0E0, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %55 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

.sink.split.dup1180:                              ; preds = %cond_592_case_1.dup1148
  call void @__quantum__qis__phasedx__body(double noundef 0x400921FB54442D18, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 6 to ptr))
  br label %cond_443_case_1.dup1234

cond_443_case_1.dup1234:                          ; preds = %.sink.split.dup1180
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 7 to ptr), ptr noundef nonnull inttoptr (i64 10 to ptr))
  %56 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 10 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 6 to ptr), ptr noundef nonnull inttoptr (i64 11 to ptr))
  %57 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 11 to ptr))
  call void @__quantum__qis__phasedx__body(double noundef 0x3FE41B2F769CF0E0, double noundef 0.000000e+00, ptr noundef nonnull inttoptr (i64 8 to ptr))
  call void @__quantum__qis__mz__body(ptr noundef nonnull inttoptr (i64 8 to ptr), ptr noundef nonnull inttoptr (i64 12 to ptr))
  %58 = call i1 @__quantum__rt__read_result(ptr noundef nonnull inttoptr (i64 12 to ptr))
  br label %__prepare_module_record_output_final

__prepare_module_record_output_final:             ; preds = %cond_443_case_1.dup1239, %cond_443_case_1.dup1238, %cond_443_case_1.dup1237, %cond_443_case_1.dup1236, %cond_443_case_1.dup1235, %cond_443_case_1.dup1234, %cond_443_case_1.dup1233, %cond_443_case_1.dup
  %phi.calluser.edge1246 = phi i1 [ %29, %cond_443_case_1.dup ], [ %38, %cond_443_case_1.dup1233 ], [ %58, %cond_443_case_1.dup1234 ], [ %35, %cond_443_case_1.dup1235 ], [ %55, %cond_443_case_1.dup1236 ], [ %49, %cond_443_case_1.dup1237 ], [ %32, %cond_443_case_1.dup1238 ], [ %52, %cond_443_case_1.dup1239 ]
  %phi.calluser.edge1245 = phi i1 [ %28, %cond_443_case_1.dup ], [ %37, %cond_443_case_1.dup1233 ], [ %57, %cond_443_case_1.dup1234 ], [ %34, %cond_443_case_1.dup1235 ], [ %54, %cond_443_case_1.dup1236 ], [ %48, %cond_443_case_1.dup1237 ], [ %31, %cond_443_case_1.dup1238 ], [ %51, %cond_443_case_1.dup1239 ]
  %phi.calluser.edge1244 = phi i1 [ %27, %cond_443_case_1.dup ], [ %36, %cond_443_case_1.dup1233 ], [ %56, %cond_443_case_1.dup1234 ], [ %33, %cond_443_case_1.dup1235 ], [ %53, %cond_443_case_1.dup1236 ], [ %47, %cond_443_case_1.dup1237 ], [ %30, %cond_443_case_1.dup1238 ], [ %50, %cond_443_case_1.dup1239 ]
  %phi.edge1240 = phi i64 [ %26, %cond_443_case_1.dup ], [ %26, %cond_443_case_1.dup1233 ], [ %46, %cond_443_case_1.dup1234 ], [ %26, %cond_443_case_1.dup1235 ], [ %46, %cond_443_case_1.dup1236 ], [ %46, %cond_443_case_1.dup1237 ], [ %26, %cond_443_case_1.dup1238 ], [ %46, %cond_443_case_1.dup1239 ]
  call void @__quantum__rt__bool_record_output(i1 noundef %0, ptr noundef nonnull @0)
  call void @__quantum__rt__bool_record_output(i1 noundef %1, ptr noundef nonnull @1)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.edge, ptr noundef nonnull @2)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.edge1129, ptr noundef nonnull @3)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.edge1130, ptr noundef nonnull @4)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.edge1131, ptr noundef nonnull @5)
  call void @__quantum__rt__int_record_output(i64 noundef %"70_2.0", ptr noundef nonnull @6)
  call void @__quantum__rt__int_record_output(i64 noundef %phi.edge1240, ptr noundef nonnull @7)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.calluser.edge1245, ptr noundef nonnull @8)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.calluser.edge1244, ptr noundef nonnull @9)
  call void @__quantum__rt__bool_record_output(i1 noundef %phi.calluser.edge1246, ptr noundef nonnull @10)
  ret void
}

declare void @__quantum__qis__mz__body(ptr, ptr writeonly) local_unnamed_addr #1

declare noundef i1 @__quantum__rt__read_result(ptr readonly) local_unnamed_addr

declare void @__quantum__qis__phasedx__body(double, double, ptr) local_unnamed_addr

declare void @__quantum__rt__bool_record_output(i1, ptr) local_unnamed_addr

declare void @__quantum__qis__reset__body(ptr) local_unnamed_addr

declare void @__quantum__rt__int_record_output(i64, ptr) local_unnamed_addr

declare void @__quantum__rt__initialize(ptr) local_unnamed_addr

attributes #0 = { "entry_point" "output_labeling_schema" "qir_profiles"="adaptive_profile" "required_num_qubits"="9" "required_num_results"="13" }
attributes #1 = { "irreversible" }

!llvm.module.flags = !{!0, !1, !2, !3}

!0 = !{i32 1, !"qir_major_version", i32 1}
!1 = !{i32 7, !"qir_minor_version", i32 0}
!2 = !{i32 1, !"dynamic_qubit_management", i1 false}
!3 = !{i32 1, !"dynamic_result_management", i1 false}
