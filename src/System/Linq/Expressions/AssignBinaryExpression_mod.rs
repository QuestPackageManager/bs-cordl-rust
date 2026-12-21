use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+AssignBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "AssignBinaryExpression", feature = "System+Linq+Expressions+AssignBinaryExpression")]
    class AssignBinaryExpression: crate::System::Linq::Expressions::BinaryExpression {
        methods {
            ctor fn New(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn _ctor(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
