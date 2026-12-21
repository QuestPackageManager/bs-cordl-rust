use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+LogicalBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "LogicalBinaryExpression", feature = "System+Linq+Expressions+LogicalBinaryExpression")]
    class LogicalBinaryExpression: crate::System::Linq::Expressions::BinaryExpression {
        fields {
            pub _NodeType_k__BackingField: crate::System::Linq::Expressions::ExpressionType,
        }
        methods {
            ctor fn New(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn _ctor(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
