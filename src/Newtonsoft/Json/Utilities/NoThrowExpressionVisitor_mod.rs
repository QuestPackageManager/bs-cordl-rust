use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+NoThrowExpressionVisitor")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "NoThrowExpressionVisitor", feature = "Newtonsoft+Json+Utilities+NoThrowExpressionVisitor")]
    class NoThrowExpressionVisitor: crate::System::Linq::Expressions::ExpressionVisitor {
        methods {
            ctor fn New();
            virtual(7) fn VisitConditional(node: __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
        }
    }
}
