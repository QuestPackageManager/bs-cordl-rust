use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression", feature = "System+Linq+Expressions+Expression")]
    class Expression: __il::Il2CppObject, contract = Expression_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Expression+BinaryExpressionProxy")]
            pub BinaryExpressionProxy = crate::System::Linq::Expressions::Expression_BinaryExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+BlockExpressionProxy")]
            pub BlockExpressionProxy = crate::System::Linq::Expressions::Expression_BlockExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+CatchBlockProxy")]
            pub CatchBlockProxy = crate::System::Linq::Expressions::Expression_CatchBlockProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+ConditionalExpressionProxy")]
            pub ConditionalExpressionProxy = crate::System::Linq::Expressions::Expression_ConditionalExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+ConstantExpressionProxy")]
            pub ConstantExpressionProxy = crate::System::Linq::Expressions::Expression_ConstantExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+DebugInfoExpressionProxy")]
            pub DebugInfoExpressionProxy = crate::System::Linq::Expressions::Expression_DebugInfoExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+DefaultExpressionProxy")]
            pub DefaultExpressionProxy = crate::System::Linq::Expressions::Expression_DefaultExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+ExtensionInfo")]
            pub ExtensionInfo = crate::System::Linq::Expressions::Expression_ExtensionInfo;
            #[cfg(feature = "System+Linq+Expressions+Expression+GotoExpressionProxy")]
            pub GotoExpressionProxy = crate::System::Linq::Expressions::Expression_GotoExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+IndexExpressionProxy")]
            pub IndexExpressionProxy = crate::System::Linq::Expressions::Expression_IndexExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+InvocationExpressionProxy")]
            pub InvocationExpressionProxy = crate::System::Linq::Expressions::Expression_InvocationExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+LabelExpressionProxy")]
            pub LabelExpressionProxy = crate::System::Linq::Expressions::Expression_LabelExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+LambdaExpressionProxy")]
            pub LambdaExpressionProxy = crate::System::Linq::Expressions::Expression_LambdaExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+ListInitExpressionProxy")]
            pub ListInitExpressionProxy = crate::System::Linq::Expressions::Expression_ListInitExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+LoopExpressionProxy")]
            pub LoopExpressionProxy = crate::System::Linq::Expressions::Expression_LoopExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+MemberExpressionProxy")]
            pub MemberExpressionProxy = crate::System::Linq::Expressions::Expression_MemberExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+MemberInitExpressionProxy")]
            pub MemberInitExpressionProxy = crate::System::Linq::Expressions::Expression_MemberInitExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+MethodCallExpressionProxy")]
            pub MethodCallExpressionProxy = crate::System::Linq::Expressions::Expression_MethodCallExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+NewArrayExpressionProxy")]
            pub NewArrayExpressionProxy = crate::System::Linq::Expressions::Expression_NewArrayExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+NewExpressionProxy")]
            pub NewExpressionProxy = crate::System::Linq::Expressions::Expression_NewExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+ParameterExpressionProxy")]
            pub ParameterExpressionProxy = crate::System::Linq::Expressions::Expression_ParameterExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+RuntimeVariablesExpressionProxy")]
            pub RuntimeVariablesExpressionProxy = crate::System::Linq::Expressions::Expression_RuntimeVariablesExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+SwitchCaseProxy")]
            pub SwitchCaseProxy = crate::System::Linq::Expressions::Expression_SwitchCaseProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+SwitchExpressionProxy")]
            pub SwitchExpressionProxy = crate::System::Linq::Expressions::Expression_SwitchExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+TryExpressionProxy")]
            pub TryExpressionProxy = crate::System::Linq::Expressions::Expression_TryExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+TypeBinaryExpressionProxy")]
            pub TypeBinaryExpressionProxy = crate::System::Linq::Expressions::Expression_TypeBinaryExpressionProxy;
            #[cfg(feature = "System+Linq+Expressions+Expression+UnaryExpressionProxy")]
            pub UnaryExpressionProxy = crate::System::Linq::Expressions::Expression_UnaryExpressionProxy;
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn Add(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn AddAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn AddAssignChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn AddChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn And(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn AndAlso_Expression_Expression0(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "AndAlso";
            static fn AndAlso_MethodInfo1(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "AndAlso";
            static fn AndAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ApplyTypeArgs(m: __il::Gc<crate::System::Reflection::MethodInfo>, typeArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn ArrayAccess_IEnumerable_1_1(array: __il::Gc<crate::System::Linq::Expressions::Expression>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::IndexExpression> = "ArrayAccess";
            static fn ArrayAccess_Il2CppArray0(array: __il::Gc<crate::System::Linq::Expressions::Expression>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::IndexExpression> = "ArrayAccess";
            static fn ArrayIndex(array: __il::Gc<crate::System::Linq::Expressions::Expression>, index: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ArrayLength(array: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Assign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn BlockCore(_cordl_type: __il::Gc<crate::System::Type>, variables: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            static fn Block_Expression_Expression0(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Expression_Expression_Expression1(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Expression_Expression_Expression_Expression2(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Expression_Expression_Expression_Expression_Expression3(arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_IEnumerable_1_4(expressions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_IEnumerable_1_IEnumerable_1_9(variables: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_IEnumerable_1_Il2CppArray7(variables: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Type_IEnumerable_1_6(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Type_IEnumerable_1_IEnumerable_1_10(_cordl_type: __il::Gc<crate::System::Type>, variables: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Type_IEnumerable_1_Il2CppArray8(_cordl_type: __il::Gc<crate::System::Type>, variables: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, expressions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Block_Type_Il2CppArray5(_cordl_type: __il::Gc<crate::System::Type>, expressions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression> = "Block";
            static fn Break(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression>;
            static fn Call_Expression_Il2CppString_Il2CppArray_Il2CppArray13(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, methodName: __il::Gc<__il::Il2CppString>, typeArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo8(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo_Expression10(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo_Expression_Expression11(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo_Expression_Expression_Expression12(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo_IEnumerable_1_14(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_Expression_MethodInfo_Il2CppArray9(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo0(method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Expression1(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Expression_Expression2(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Expression_Expression_Expression3(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Expression_Expression_Expression_Expression4(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Expression_Expression_Expression_Expression_Expression5(method: __il::Gc<crate::System::Reflection::MethodInfo>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_IEnumerable_1_7(method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Call_MethodInfo_Il2CppArray6(method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::MethodCallExpression> = "Call";
            static fn Coalesce(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Condition_Expression_Expression_Expression0(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::ConditionalExpression> = "Condition";
            static fn Condition_Type1(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::ConditionalExpression> = "Condition";
            static fn Constant_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Linq::Expressions::ConstantExpression> = "Constant";
            static fn Constant_Type1(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::ConstantExpression> = "Constant";
            static fn ConvertChecked(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Convert_Expression_Type0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "Convert";
            static fn Convert_MethodInfo1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "Convert";
            static fn CreateLambda(delegateType: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
            static fn Decrement(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Default(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::DefaultExpression>;
            static fn Divide(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn DivideAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Empty() -> __il::Gc<crate::System::Linq::Expressions::DefaultExpression>;
            static fn Equal_Expression_Expression0(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "Equal";
            static fn Equal__cordl_bool_MethodInfo1(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "Equal";
            static fn ExclusiveOr(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ExclusiveOrAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Field_FieldInfo0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression> = "Field";
            static fn Field_Il2CppString1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, fieldName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression> = "Field";
            static fn FindMethod(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, typeArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>, flags: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetComparisonOperator(binaryType: crate::System::Linq::Expressions::ExpressionType, opName: __il::Gc<__il::Il2CppString>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetEqualityComparisonOperator(binaryType: crate::System::Linq::Expressions::ExpressionType, opName: __il::Gc<__il::Il2CppString>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetInvokeMethod(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetMethodBasedAssignOperator(binaryType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetMethodBasedBinaryOperator(binaryType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetMethodBasedCoercionOperator(unaryType: crate::System::Linq::Expressions::ExpressionType, operand: __il::Gc<crate::System::Linq::Expressions::Expression>, convertToType: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn GetMethodBasedUnaryOperator(unaryType: crate::System::Linq::Expressions::ExpressionType, operand: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn GetOptimizedBlockExpression(expressions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::BlockExpression>;
            static fn GetParametersForValidation(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn GetResultTypeOfShift(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetUserDefinedAssignOperatorOrThrow(binaryType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetUserDefinedBinaryOperatorOrThrow(binaryType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GetUserDefinedBinaryOperator_Il2CppString_Expression_Expression__cordl_bool0(binaryType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "GetUserDefinedBinaryOperator";
            static fn GetUserDefinedBinaryOperator_Type_Type_Il2CppString1(binaryType: crate::System::Linq::Expressions::ExpressionType, leftType: __il::Gc<crate::System::Type>, rightType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetUserDefinedBinaryOperator";
            static fn GetUserDefinedCoercion(coercionType: crate::System::Linq::Expressions::ExpressionType, expression: __il::Gc<crate::System::Linq::Expressions::Expression>, convertToType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn GetUserDefinedCoercionOrThrow(coercionType: crate::System::Linq::Expressions::ExpressionType, expression: __il::Gc<crate::System::Linq::Expressions::Expression>, convertToType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn GetUserDefinedUnaryOperator(unaryType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>, operand: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn GetUserDefinedUnaryOperatorOrThrow(unaryType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>, operand: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Goto_Expression1(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression> = "Goto";
            static fn Goto_Type0(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression> = "Goto";
            static fn GreaterThan(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn GreaterThanOrEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn IfThen(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>;
            static fn Increment(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Invoke_Expression0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_Expression1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_Expression_Expression2(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_Expression_Expression_Expression3(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_Expression_Expression_Expression_Expression4(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_Expression_Expression_Expression_Expression_Expression5(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arg0: __il::Gc<crate::System::Linq::Expressions::Expression>, arg1: __il::Gc<crate::System::Linq::Expressions::Expression>, arg2: __il::Gc<crate::System::Linq::Expressions::Expression>, arg3: __il::Gc<crate::System::Linq::Expressions::Expression>, arg4: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn Invoke_IEnumerable_1_6(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, arguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::InvocationExpression> = "Invoke";
            static fn IsCompatible(m: __il::Gc<crate::System::Reflection::MethodBase>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> bool;
            static fn IsFalse(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn IsLiftingConditionalLogicalOperator(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>, binaryType: crate::System::Linq::Expressions::ExpressionType) -> bool;
            static fn IsNullComparison(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            static fn IsNullConstant(e: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            static fn IsSimpleShift(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>) -> bool;
            static fn IsTrue(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn IsValidLiftedConditionalLogicalOperator(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>, pms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>) -> bool;
            static fn Label_2() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget> = "Label";
            static fn Label_Il2CppString3(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::LabelTarget> = "Label";
            static fn Label_LabelTarget0(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::LabelExpression> = "Label";
            static fn Label_LabelTarget_Expression1(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, defaultValue: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::LabelExpression> = "Label";
            static fn Label_Type4(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::LabelTarget> = "Label";
            static fn Label_Type_Il2CppString5(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::LabelTarget> = "Label";
            static fn Lambda_Expression_IEnumerable_1_1<TDelegate>(body: __il::Gc<crate::System::Linq::Expressions::Expression>, parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>> = "Lambda";
            static fn Lambda_Expression_Il2CppArray0<TDelegate>(body: __il::Gc<crate::System::Linq::Expressions::Expression>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>> = "Lambda";
            static fn Lambda_Expression_Il2CppString__cordl_bool_IEnumerable_1_3<TDelegate>(body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>> = "Lambda";
            static fn Lambda_Expression__cordl_bool_IEnumerable_1_2<TDelegate>(body: __il::Gc<crate::System::Linq::Expressions::Expression>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>> = "Lambda";
            static fn Lambda_Type_Expression_Il2CppArray4(delegateType: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression> = "Lambda";
            static fn Lambda_Type_Expression_Il2CppString__cordl_bool_IEnumerable_1_5(delegateType: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression> = "Lambda";
            static fn LeftShift(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn LeftShiftAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn LessThan(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn LessThanOrEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Loop(body: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_break: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, _cordl_continue: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::LoopExpression>;
            static fn MakeBinary_ExpressionType_Expression_Expression__cordl_bool_MethodInfo0(binaryType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "MakeBinary";
            static fn MakeBinary_LambdaExpression1(binaryType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "MakeBinary";
            static fn MakeCatchBlock(_cordl_type: __il::Gc<crate::System::Type>, variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, filter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            static fn MakeGoto(kind: crate::System::Linq::Expressions::GotoExpressionKind, target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression>;
            static fn MakeIndex(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::IndexExpression>;
            static fn MakeIndexProperty(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, paramName: __il::Gc<__il::Il2CppString>, argList: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::IndexExpression>;
            static fn MakeMemberAccess(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression>;
            static fn MakeOpAssignUnary(kind: crate::System::Linq::Expressions::ExpressionType, expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn MakeTry(_cordl_type: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, finally: __il::Gc<crate::System::Linq::Expressions::Expression>, fault: __il::Gc<crate::System::Linq::Expressions::Expression>, handlers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>) -> __il::Gc<crate::System::Linq::Expressions::TryExpression>;
            static fn MakeUnary(unaryType: crate::System::Linq::Expressions::ExpressionType, operand: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Modulo(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ModuloAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Multiply(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn MultiplyAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn MultiplyAssignChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn MultiplyChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Negate(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn NegateChecked(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            ctor fn New();
            static fn NewArrayBounds(_cordl_type: __il::Gc<crate::System::Type>, bounds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::NewArrayExpression>;
            static fn NewArrayInit_IEnumerable_1_1(_cordl_type: __il::Gc<crate::System::Type>, initializers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::NewArrayExpression> = "NewArrayInit";
            static fn NewArrayInit_Il2CppArray0(_cordl_type: __il::Gc<crate::System::Type>, initializers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::NewArrayExpression> = "NewArrayInit";
            static fn NotEqual_Expression_Expression0(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "NotEqual";
            static fn NotEqual__cordl_bool_MethodInfo1(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, liftToNull: bool, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression> = "NotEqual";
            static fn Not_Expression0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "Not";
            static fn Not_MethodInfo1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "Not";
            static fn OnesComplement(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Or(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn OrAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn OrElse(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ParameterIsAssignable(pi: __il::Gc<crate::System::Reflection::ParameterInfo>, argType: __il::Gc<crate::System::Type>) -> bool;
            static fn Parameter_Il2CppString1(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression> = "Parameter";
            static fn Parameter_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression> = "Parameter";
            static fn PostDecrementAssign(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn PostIncrementAssign(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Power(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn PowerAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn PreDecrementAssign(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn PreIncrementAssign_Expression0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "PreIncrementAssign";
            static fn PreIncrementAssign_MethodInfo1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression> = "PreIncrementAssign";
            static fn Property_Il2CppString1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression> = "Property";
            static fn Property_PropertyInfo2(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, property: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression> = "Property";
            static fn Property_PropertyInfo_IEnumerable_1_0(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, arguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Linq::Expressions::IndexExpression> = "Property";
            static fn Quote(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            virtual(7) fn Reduce() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn ReduceAndCheck() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn ReferenceEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ReferenceNotEqual(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn RequiresCanRead(items: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, paramName: __il::Gc<__il::Il2CppString>);
            static fn RequiresCanWrite(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, paramName: __il::Gc<__il::Il2CppString>);
            static fn Return_Expression1(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression> = "Return";
            static fn Return_LabelTarget0(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression> = "Return";
            static fn RightShift(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn RightShiftAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Subtract(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn SubtractAssign(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn SubtractAssignChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn SubtractChecked(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn Throw(value: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryFinally(body: __il::Gc<crate::System::Linq::Expressions::Expression>, finally: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::TryExpression>;
            static fn TryQuote(parameterType: __il::Gc<crate::System::Type>, argument: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Expression>>) -> bool;
            static fn TypeAs(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn TypeEqual(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>;
            static fn TypeIs(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>;
            static fn UnaryPlus(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Unbox(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            static fn Validate(_cordl_type: __il::Gc<crate::System::Type>, allowByRef: bool);
            static fn ValidateAccessor(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, arguments: __il::ByRefMut<__il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>>, paramName: __il::Gc<__il::Il2CppString>);
            static fn ValidateAccessorArgumentTypes(method: __il::Gc<crate::System::Reflection::MethodInfo>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, arguments: __il::ByRefMut<__il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>>, paramName: __il::Gc<__il::Il2CppString>);
            static fn ValidateArgumentCount(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, count: i32, pis: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>);
            static fn ValidateArgumentTypes(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, arguments: __il::ByRefMut<__il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>>, methodParamName: __il::Gc<__il::Il2CppString>);
            static fn ValidateCallInstanceType(instanceType: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            static fn ValidateCoalesceArgTypes(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn ValidateGoto(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Expression>>, targetParameter: __il::Gc<__il::Il2CppString>, valueParameter: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn ValidateGotoType(expectedType: __il::Gc<crate::System::Type>, value: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Expression>>, paramName: __il::Gc<__il::Il2CppString>);
            static fn ValidateIndexedProperty(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, indexer: __il::Gc<crate::System::Reflection::PropertyInfo>, paramName: __il::Gc<__il::Il2CppString>, argList: __il::ByRefMut<__il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>>);
            static fn ValidateLambdaArgs(delegateType: __il::Gc<crate::System::Type>, body: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Expression>>, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, paramName: __il::Gc<__il::Il2CppString>);
            static fn ValidateMethodAndGetParameters(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn ValidateMethodInfo(method: __il::Gc<crate::System::Reflection::MethodInfo>, paramName: __il::Gc<__il::Il2CppString>);
            static fn ValidateOneArgument(method: __il::Gc<crate::System::Reflection::MethodBase>, nodeKind: crate::System::Linq::Expressions::ExpressionType, arg: __il::Gc<crate::System::Linq::Expressions::Expression>, pi: __il::Gc<crate::System::Reflection::ParameterInfo>, methodParamName: __il::Gc<__il::Il2CppString>, argumentParamName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn ValidateOpAssignConversionLambda(conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>, left: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>, nodeType: crate::System::Linq::Expressions::ExpressionType);
            static fn ValidateOperator(method: __il::Gc<crate::System::Reflection::MethodInfo>);
            static fn ValidateParamswithOperandsOrThrow(paramType: __il::Gc<crate::System::Type>, operandType: __il::Gc<crate::System::Type>, exprType: crate::System::Linq::Expressions::ExpressionType, name: __il::Gc<__il::Il2CppString>);
            static fn ValidateStaticOrInstanceMethod(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            static fn ValidateTryAndCatchHaveSameType(_cordl_type: __il::Gc<crate::System::Type>, tryBody: __il::Gc<crate::System::Linq::Expressions::Expression>, handlers: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>);
            static fn ValidateUserDefinedConditionalLogicOperator(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            static fn ValidateVariables(varList: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, collectionName: __il::Gc<__il::Il2CppString>);
            static fn Variable(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
            static fn VerifyOpTrueFalse(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Type>, opTrue: __il::Gc<crate::System::Reflection::MethodInfo>, paramName: __il::Gc<__il::Il2CppString>);
            virtual(8) fn VisitChildren(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_CanReduce() -> bool;
            virtual(4) fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            virtual(5) fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+BinaryExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/BinaryExpressionProxy", feature = "System+Linq+Expressions+Expression+BinaryExpressionProxy")]
    class Expression_BinaryExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+BlockExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/BlockExpressionProxy", feature = "System+Linq+Expressions+Expression+BlockExpressionProxy")]
    class Expression_BlockExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+CatchBlockProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/CatchBlockProxy", feature = "System+Linq+Expressions+Expression+CatchBlockProxy")]
    class Expression_CatchBlockProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+ConditionalExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/ConditionalExpressionProxy", feature = "System+Linq+Expressions+Expression+ConditionalExpressionProxy")]
    class Expression_ConditionalExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+ConstantExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/ConstantExpressionProxy", feature = "System+Linq+Expressions+Expression+ConstantExpressionProxy")]
    class Expression_ConstantExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+DebugInfoExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/DebugInfoExpressionProxy", feature = "System+Linq+Expressions+Expression+DebugInfoExpressionProxy")]
    class Expression_DebugInfoExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+DefaultExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/DefaultExpressionProxy", feature = "System+Linq+Expressions+Expression+DefaultExpressionProxy")]
    class Expression_DefaultExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+ExtensionInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/ExtensionInfo", feature = "System+Linq+Expressions+Expression+ExtensionInfo")]
    class Expression_ExtensionInfo: __il::Il2CppObject {
        fields {
            pub NodeType: crate::System::Linq::Expressions::ExpressionType,
            pub Type: __il::Gc<crate::System::Type>,
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+GotoExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/GotoExpressionProxy", feature = "System+Linq+Expressions+Expression+GotoExpressionProxy")]
    class Expression_GotoExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+IndexExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/IndexExpressionProxy", feature = "System+Linq+Expressions+Expression+IndexExpressionProxy")]
    class Expression_IndexExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+InvocationExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/InvocationExpressionProxy", feature = "System+Linq+Expressions+Expression+InvocationExpressionProxy")]
    class Expression_InvocationExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+LabelExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/LabelExpressionProxy", feature = "System+Linq+Expressions+Expression+LabelExpressionProxy")]
    class Expression_LabelExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+LambdaExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/LambdaExpressionProxy", feature = "System+Linq+Expressions+Expression+LambdaExpressionProxy")]
    class Expression_LambdaExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+ListInitExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/ListInitExpressionProxy", feature = "System+Linq+Expressions+Expression+ListInitExpressionProxy")]
    class Expression_ListInitExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+LoopExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/LoopExpressionProxy", feature = "System+Linq+Expressions+Expression+LoopExpressionProxy")]
    class Expression_LoopExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+MemberExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/MemberExpressionProxy", feature = "System+Linq+Expressions+Expression+MemberExpressionProxy")]
    class Expression_MemberExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+MemberInitExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/MemberInitExpressionProxy", feature = "System+Linq+Expressions+Expression+MemberInitExpressionProxy")]
    class Expression_MemberInitExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+MethodCallExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/MethodCallExpressionProxy", feature = "System+Linq+Expressions+Expression+MethodCallExpressionProxy")]
    class Expression_MethodCallExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+NewArrayExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/NewArrayExpressionProxy", feature = "System+Linq+Expressions+Expression+NewArrayExpressionProxy")]
    class Expression_NewArrayExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+NewExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/NewExpressionProxy", feature = "System+Linq+Expressions+Expression+NewExpressionProxy")]
    class Expression_NewExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+ParameterExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/ParameterExpressionProxy", feature = "System+Linq+Expressions+Expression+ParameterExpressionProxy")]
    class Expression_ParameterExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+RuntimeVariablesExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/RuntimeVariablesExpressionProxy", feature = "System+Linq+Expressions+Expression+RuntimeVariablesExpressionProxy")]
    class Expression_RuntimeVariablesExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+SwitchCaseProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/SwitchCaseProxy", feature = "System+Linq+Expressions+Expression+SwitchCaseProxy")]
    class Expression_SwitchCaseProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+SwitchExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/SwitchExpressionProxy", feature = "System+Linq+Expressions+Expression+SwitchExpressionProxy")]
    class Expression_SwitchExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+TryExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/TryExpressionProxy", feature = "System+Linq+Expressions+Expression+TryExpressionProxy")]
    class Expression_TryExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+TypeBinaryExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/TypeBinaryExpressionProxy", feature = "System+Linq+Expressions+Expression+TypeBinaryExpressionProxy")]
    class Expression_TypeBinaryExpressionProxy: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression+UnaryExpressionProxy")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression/UnaryExpressionProxy", feature = "System+Linq+Expressions+Expression+UnaryExpressionProxy")]
    class Expression_UnaryExpressionProxy: __il::Il2CppObject {}
}
