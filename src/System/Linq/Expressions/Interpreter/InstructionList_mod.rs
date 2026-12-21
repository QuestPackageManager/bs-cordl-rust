use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InstructionList")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InstructionList", feature = "System+Linq+Expressions+Interpreter+InstructionList")]
    class InstructionList: __il::Il2CppObject {
        fields {
            pub _instructions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>,
            pub _objects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
            pub _currentStackDepth: i32,
            pub _maxStackDepth: i32,
            pub _currentContinuationsDepth: i32,
            pub _maxContinuationDepth: i32,
            pub _runtimeLabelCount: i32,
            pub _labels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>>>,
            pub _debugCookies: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Collections::Generic::KeyValuePair_2<i32, __il::Gc<__il::Il2CppObject>>>>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InstructionList+DebugView")]
            pub DebugView = crate::System::Linq::Expressions::Interpreter::InstructionList_DebugView;
        }
        methods {
            static fn AssignLocalBoxed(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            inst fn BuildRuntimeLabels() -> __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::RuntimeLabel>>;
            inst fn Emit(instruction: __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>);
            inst fn EmitAdd(_cordl_type: __il::Gc<crate::System::Type>, checked: bool);
            inst fn EmitAnd(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitArrayLength();
            inst fn EmitAssignLocal(index: i32);
            inst fn EmitAssignLocalBoxed(index: i32);
            inst fn EmitAssignLocalToClosure(index: i32);
            inst fn EmitBranchFalse(elseLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitBranchTrue(elseLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitBranch_BranchLabel1(label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>) = "EmitBranch";
            inst fn EmitBranch_BranchLabel__cordl_bool__cordl_bool2(label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>, hasResult: bool, hasValue: bool) = "EmitBranch";
            inst fn EmitBranch_OffsetInstruction_BranchLabel0(instruction: __il::Gc<crate::System::Linq::Expressions::Interpreter::OffsetInstruction>, label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>) = "EmitBranch";
            inst fn EmitByRefCall(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, byrefArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>>>);
            inst fn EmitByRefNew(constructorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, updaters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>>>);
            inst fn EmitCall_Il2CppArray1(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>) = "EmitCall";
            inst fn EmitCall_MethodInfo0(method: __il::Gc<crate::System::Reflection::MethodInfo>) = "EmitCall";
            inst fn EmitCast(toType: __il::Gc<crate::System::Type>);
            inst fn EmitCastReferenceToEnum(toType: __il::Gc<crate::System::Type>);
            inst fn EmitCastToEnum(toType: __il::Gc<crate::System::Type>);
            inst fn EmitCoalescingBranch(leftNotNull: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitConvertToUnderlying(to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn EmitCreateDelegate(creator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>);
            inst fn EmitDecrement(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitDefaultValue(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitDiv(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitDup();
            inst fn EmitEnterExceptionFilter();
            inst fn EmitEnterExceptionHandlerNonVoid();
            inst fn EmitEnterExceptionHandlerVoid();
            inst fn EmitEnterFault(faultStartLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitEnterFinally(finallyStartLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitEnterTryCatch();
            inst fn EmitEnterTryFault(tryEnd: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::EnterTryFaultInstruction>;
            inst fn EmitEnterTryFinally(finallyStartLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitEqual(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitExclusiveOr(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitGetArrayItem();
            inst fn EmitGoto(label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>, hasResult: bool, hasValue: bool, labelTargetGetsValue: bool);
            inst fn EmitGreaterThan(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitGreaterThanOrEqual(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitIncrement(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitInitializeLocal(index: i32, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitInitializeParameter(index: i32);
            inst fn EmitIntSwitch<T>(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, i32>>);
            inst fn EmitLeaveExceptionFilter();
            inst fn EmitLeaveExceptionHandler(hasValue: bool, tryExpressionEndLabel: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn EmitLeaveFault();
            inst fn EmitLeaveFinally();
            inst fn EmitLeftShift(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitLessThan(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitLessThanOrEqual(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitLoadField(field: __il::Gc<crate::System::Reflection::FieldInfo>);
            inst fn EmitLoadLocal(index: i32);
            inst fn EmitLoadLocalBoxed(index: i32);
            inst fn EmitLoadLocalFromClosure(index: i32);
            inst fn EmitLoadLocalFromClosureBoxed(index: i32);
            inst fn EmitLoad_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "EmitLoad";
            inst fn EmitLoad_Il2CppObject_Type2(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) = "EmitLoad";
            inst fn EmitLoad__cordl_bool1(value: bool) = "EmitLoad";
            inst fn EmitModulo(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitMul(_cordl_type: __il::Gc<crate::System::Type>, checked: bool);
            inst fn EmitNegate(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitNegateChecked(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitNew(constructorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>);
            inst fn EmitNewArray(elementType: __il::Gc<crate::System::Type>);
            inst fn EmitNewArrayBounds(elementType: __il::Gc<crate::System::Type>, rank: i32);
            inst fn EmitNewArrayInit(elementType: __il::Gc<crate::System::Type>, elementCount: i32);
            inst fn EmitNewRuntimeVariables(count: i32);
            inst fn EmitNot(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitNotEqual(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool);
            inst fn EmitNullableCall(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>);
            inst fn EmitNumericConvertChecked(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn EmitNumericConvertUnchecked(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn EmitOr(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitPop();
            inst fn EmitRethrow();
            inst fn EmitRethrowVoid();
            inst fn EmitRightShift(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitSetArrayItem();
            inst fn EmitStoreField(field: __il::Gc<crate::System::Reflection::FieldInfo>);
            inst fn EmitStoreLocal(index: i32);
            inst fn EmitStoreLocalBoxed(index: i32);
            inst fn EmitStoreLocalToClosure(index: i32);
            inst fn EmitStringSwitch(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>, nullCase: __il::Gc<crate::System::Runtime::CompilerServices::StrongBox_1<i32>>);
            inst fn EmitSub(_cordl_type: __il::Gc<crate::System::Type>, checked: bool);
            inst fn EmitThrow();
            inst fn EmitThrowVoid();
            inst fn EmitTypeAs(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EmitTypeEquals();
            inst fn EmitTypeIs(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EnsureLabelIndex(label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>) -> i32;
            inst fn FixupBranch(branchIndex: i32, offset: i32);
            inst fn GetInstruction(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            inst fn GetLoadField(field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn InitImmutableRefBox(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn InitReference(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn LoadLocalBoxed(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            inst fn MakeLabel() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>;
            inst fn MarkLabel(label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>);
            inst fn MarkRuntimeLabel() -> i32;
            ctor fn New();
            static fn Parameter(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn ParameterBox(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn StoreLocalBoxed(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            inst fn SwitchToBoxed(index: i32, instructionIndex: i32);
            inst fn ToArray() -> crate::System::Linq::Expressions::Interpreter::InstructionArray;
            inst fn UnEmit();
            inst fn UpdateStackDepth(instruction: __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>);
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_CurrentContinuationsDepth() -> i32;
            inst fn get_CurrentStackDepth() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InstructionList+DebugView")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InstructionList/DebugView", feature = "System+Linq+Expressions+Interpreter+InstructionList+DebugView")]
    class InstructionList_DebugView: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InstructionList+DebugView+InstructionView")]
            pub InstructionView = crate::System::Linq::Expressions::Interpreter::InstructionList_DebugView_InstructionView;
        }
        methods {
            static fn GetInstructionViews(instructions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>, objects: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppObject>>>, labelIndexer: __il::Gc<crate::System::Func_2<i32, i32>>, debugCookies: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::System::Collections::Generic::KeyValuePair_2<i32, __il::Gc<__il::Il2CppObject>>>>) -> __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::InstructionList_DebugView_InstructionView>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+InstructionList+DebugView+InstructionView"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InstructionList/DebugView/InstructionView", feature = "System+Linq+Expressions+Interpreter+InstructionList+DebugView+InstructionView")]
    struct InstructionList_DebugView_InstructionView {
        fields {
            pub _index: i32,
            pub _stackDepth: i32,
            pub _continuationsDepth: i32,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _instruction: __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>,
        }
        methods {
            inst fn GetValue() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(instruction: __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>, name: __il::Gc<__il::Il2CppString>, index: i32, stackDepth: i32, continuationsDepth: i32) = ".ctor";
        }
    }
}
