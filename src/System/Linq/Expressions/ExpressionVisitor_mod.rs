use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ExpressionVisitor")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ExpressionVisitor", feature = "System+Linq+Expressions+ExpressionVisitor")]
    class ExpressionVisitor: __il::Il2CppObject, contract = ExpressionVisitor_Methods {
        methods {
            ctor fn New();
            static fn ValidateBinary(before: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>, after: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::BinaryExpression>;
            static fn ValidateChildType(before: __il::Gc<crate::System::Type>, after: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>);
            static fn ValidateUnary(before: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>, after: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::UnaryExpression>;
            inst fn VisitAndConvert_ReadOnlyCollection_1_1<T>(nodes: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>, callerName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>> = "VisitAndConvert";
            inst fn VisitAndConvert_T0<T>(node: T, callerName: __il::Gc<__il::Il2CppString>) -> T = "VisitAndConvert";
            inst fn VisitArguments(nodes: __il::Gc<crate::System::Linq::Expressions::IArgumentProvider>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            virtual(5) fn VisitBinary(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(6) fn VisitBlock(node: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(22) fn VisitCatchBlock(node: __il::Gc<crate::System::Linq::Expressions::CatchBlock>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            virtual(7) fn VisitConditional(node: __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(8) fn VisitConstant(node: __il::Gc<crate::System::Linq::Expressions::ConstantExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(9) fn VisitDefault(node: __il::Gc<crate::System::Linq::Expressions::DefaultExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(10) fn VisitExtension(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(11) fn VisitGoto(node: __il::Gc<crate::System::Linq::Expressions::GotoExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(18) fn VisitIndex(node: __il::Gc<crate::System::Linq::Expressions::IndexExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn VisitInvocation(node: __il::Gc<crate::System::Linq::Expressions::InvocationExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(14) fn VisitLabel(node: __il::Gc<crate::System::Linq::Expressions::LabelExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(13) fn VisitLabelTarget(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
            virtual(15) fn VisitLambda<T>(node: __il::Gc<crate::System::Linq::Expressions::Expression_1<T>>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(16) fn VisitLoop(node: __il::Gc<crate::System::Linq::Expressions::LoopExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(17) fn VisitMember(node: __il::Gc<crate::System::Linq::Expressions::MemberExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(19) fn VisitMethodCall(node: __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(20) fn VisitNewArray(node: __il::Gc<crate::System::Linq::Expressions::NewArrayExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(21) fn VisitParameter(node: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn VisitParameters(nodes: __il::Gc<crate::System::Linq::Expressions::IParameterProvider>, callerName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
            virtual(23) fn VisitTry(node: __il::Gc<crate::System::Linq::Expressions::TryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(24) fn VisitTypeBinary(node: __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(25) fn VisitUnary(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(4) fn Visit_Expression0(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::Expression> = "Visit";
            inst fn Visit_ReadOnlyCollection_1_1(nodes: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>> = "Visit";
            static fn Visit_ReadOnlyCollection_1_Func_2_2<T>(nodes: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>, elementVisitor: __il::Gc<crate::System::Func_2<T, T>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>> = "Visit";
            inst fn _ctor() = ".ctor";
        }
    }
}
