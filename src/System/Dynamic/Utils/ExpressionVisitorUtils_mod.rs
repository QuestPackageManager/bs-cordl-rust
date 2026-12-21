use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+ExpressionVisitorUtils")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "ExpressionVisitorUtils", feature = "System+Dynamic+Utils+ExpressionVisitorUtils")]
    class ExpressionVisitorUtils: __il::Il2CppObject {
        methods {
            static fn VisitArguments(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>, nodes: __il::Gc<crate::System::Linq::Expressions::IArgumentProvider>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            static fn VisitBlockExpressions(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>, block: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            static fn VisitParameters(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>, nodes: __il::Gc<crate::System::Linq::Expressions::IParameterProvider>, callerName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>;
        }
    }
}
