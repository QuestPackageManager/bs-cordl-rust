use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LightCompiler")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LightCompiler", feature = "System+Linq+Expressions+Interpreter+LightCompiler")]
    class LightCompiler: __il::Il2CppObject {
        fields {
            pub _instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>,
            pub _locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>,
            pub _debugInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>>,
            pub _treeLabels: __il::Gc<crate::System::Linq::Expressions::Interpreter::HybridReferenceDictionary_2<__il::Gc<crate::System::Linq::Expressions::LabelTarget>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>>>,
            pub _labelBlock: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>,
            pub _exceptionForRethrowStack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>,
            pub _parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightCompiler>,
            pub _guard: __il::Gc<crate::System::Linq::Expressions::StackGuard>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LightCompiler+QuoteVisitor")]
            pub QuoteVisitor = crate::System::Linq::Expressions::Interpreter::LightCompiler_QuoteVisitor;
        }
        methods {
            inst fn CheckRethrow();
            inst fn CompileAddress(node: __il::Gc<crate::System::Linq::Expressions::Expression>, index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>;
            inst fn CompileAndAlsoBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileArithmetic(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileArrayIndexAddress(array: __il::Gc<crate::System::Linq::Expressions::Expression>, index: __il::Gc<crate::System::Linq::Expressions::Expression>, argumentIndex: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>;
            inst fn CompileAsVoid(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileAssignBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>, asVoid: bool);
            inst fn CompileBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileBlockEnd(locals: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::LocalDefinition>>);
            inst fn CompileBlockExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>, asVoid: bool);
            inst fn CompileBlockStart(node: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::LocalDefinition>>;
            inst fn CompileCoalesceBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileComparison(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>);
            inst fn CompileConditionalExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>, asVoid: bool);
            inst fn CompileConstantExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileConvertToType(typeFrom: __il::Gc<crate::System::Type>, typeTo: __il::Gc<crate::System::Type>, isChecked: bool, isLiftedToNull: bool);
            inst fn CompileConvertUnaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileDebugInfoExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileDefaultExpression_Expression0(expr: __il::Gc<crate::System::Linq::Expressions::Expression>) = "CompileDefaultExpression";
            inst fn CompileDefaultExpression_Type1(_cordl_type: __il::Gc<crate::System::Type>) = "CompileDefaultExpression";
            inst fn CompileEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftedToNull: bool);
            inst fn CompileGetBoxedVariable(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>);
            inst fn CompileGetVariable(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>);
            inst fn CompileGotoExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileIndexAssignment(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, asVoid: bool);
            inst fn CompileIndexExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileIntSwitchExpression<T>(node: __il::Gc<crate::System::Linq::Expressions::SwitchExpression>);
            inst fn CompileInvocationExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileLabelExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileLambdaExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileLiftedLogicalBinaryExpression(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, andAlso: bool);
            inst fn CompileListInit(initializers: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ElementInit>>>);
            inst fn CompileListInitExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileLogicalBinaryExpression(b: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, andAlso: bool);
            inst fn CompileLoopExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileMember(from: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::MemberInfo>, forBinding: bool);
            inst fn CompileMemberAssignment_BinaryExpression__cordl_bool0(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, asVoid: bool) = "CompileMemberAssignment";
            inst fn CompileMemberAssignment__cordl_bool_MemberInfo_Expression__cordl_bool1(asVoid: bool, refMember: __il::Gc<crate::System::Reflection::MemberInfo>, value: __il::Gc<crate::System::Linq::Expressions::Expression>, forBinding: bool) = "CompileMemberAssignment";
            inst fn CompileMemberExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileMemberInit(bindings: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::MemberBinding>>>);
            inst fn CompileMemberInitExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileMethodCallExpression_Expression0(expr: __il::Gc<crate::System::Linq::Expressions::Expression>) = "CompileMethodCallExpression";
            inst fn CompileMethodCallExpression_MethodInfo_IArgumentProvider1(object: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<crate::System::Linq::Expressions::IArgumentProvider>) = "CompileMethodCallExpression";
            inst fn CompileMethodLogicalBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, andAlso: bool);
            inst fn CompileMultiDimArrayAccess(array: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<crate::System::Linq::Expressions::IArgumentProvider>, index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>;
            inst fn CompileNewArrayExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileNewExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileNoLabelPush(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileNotEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftedToNull: bool);
            inst fn CompileNotExpression(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>);
            inst fn CompileOrElseBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileParameterExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileQuoteUnaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileRuntimeVariablesExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileSetVariable(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, isVoid: bool);
            inst fn CompileStringSwitchExpression(node: __il::Gc<crate::System::Linq::Expressions::SwitchExpression>);
            inst fn CompileSwitchExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileThrowUnaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>, asVoid: bool);
            inst fn CompileTop(node: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>;
            inst fn CompileTryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileTryFaultExpression(expr: __il::Gc<crate::System::Linq::Expressions::TryExpression>);
            inst fn CompileTypeAsExpression(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>);
            inst fn CompileTypeEqualExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileTypeIsExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileUnaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileUnboxUnaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn CompileUnliftedLogicalBinaryExpression(expr: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, andAlso: bool);
            inst fn CompileVariableAssignment(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, asVoid: bool);
            inst fn Compile_Expression1(expr: __il::Gc<crate::System::Linq::Expressions::Expression>) = "Compile";
            inst fn Compile__cordl_bool0(expr: __il::Gc<crate::System::Linq::Expressions::Expression>, asVoid: bool) = "Compile";
            inst fn DefineBlockLabels(node: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn DefineLabel(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>;
            inst fn EmitCopyValueType(valueType: __il::Gc<crate::System::Type>);
            inst fn EmitIndexGet(index: __il::Gc<crate::System::Linq::Expressions::IndexExpression>);
            inst fn EmitThisForMethodCall(node: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn EmitUnaryBoolCheck(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>);
            inst fn EmitUnaryMethodCall(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>);
            inst fn EnsureAvailableForClosure(expr: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>;
            inst fn EnsureLabel(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>;
            static fn GetMemberType(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            inst fn LoadLocalNoValueTypeCopy(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>);
            inst fn MakeInterpreter(lambdaName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>;
            inst fn MaybeMutableValueType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New_0();
            ctor fn New_LightCompiler1(parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightCompiler>);
            inst fn PopLabelBlock(kind: crate::System::Linq::Expressions::Interpreter::LabelScopeKind);
            inst fn PushLabelBlock(_cordl_type: crate::System::Linq::Expressions::Interpreter::LabelScopeKind);
            inst fn ReferenceLabel(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelInfo>;
            inst fn ResolveLocal(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>;
            static fn ShouldWritebackNode(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            inst fn TryPushLabelBlock(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_LightCompiler1(parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightCompiler>) = ".ctor";
            inst fn get_Instructions() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LightCompiler+QuoteVisitor")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LightCompiler/QuoteVisitor", feature = "System+Linq+Expressions+Interpreter+LightCompiler+QuoteVisitor")]
    class LightCompiler_QuoteVisitor: crate::System::Linq::Expressions::ExpressionVisitor {
        fields {
            pub _definedParameters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, i32>>,
            pub _hoistedParameters: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>,
        }
        methods {
            ctor fn New();
            inst fn PopParameters(parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>);
            inst fn PushParameters(parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>);
            virtual(6) fn VisitBlock(node: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(22) fn VisitCatchBlock(node: __il::Gc<crate::System::Linq::Expressions::CatchBlock>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            virtual(15) fn VisitLambda<T>(node: __il::Gc<crate::System::Linq::Expressions::Expression_1<T>>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(21) fn VisitParameter(node: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
        }
    }
}
