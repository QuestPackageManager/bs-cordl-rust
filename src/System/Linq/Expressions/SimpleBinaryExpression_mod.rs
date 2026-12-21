use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+SimpleBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "SimpleBinaryExpression", feature = "System+Linq+Expressions+SimpleBinaryExpression")]
    class SimpleBinaryExpression: crate::System::Linq::Expressions::BinaryExpression {
        fields {
            pub _NodeType_k__BackingField: crate::System::Linq::Expressions::ExpressionType,
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
