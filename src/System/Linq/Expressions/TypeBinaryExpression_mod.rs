use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+TypeBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "TypeBinaryExpression", feature = "System+Linq+Expressions+TypeBinaryExpression")]
    class TypeBinaryExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _NodeType_k__BackingField: crate::System::Linq::Expressions::ExpressionType,
            pub _Expression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _TypeOperand_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, typeOperand: __il::Gc<crate::System::Type>, nodeType: crate::System::Linq::Expressions::ExpressionType);
            inst fn Update(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>;
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, typeOperand: __il::Gc<crate::System::Type>, nodeType: crate::System::Linq::Expressions::ExpressionType) = ".ctor";
            inst fn get_Expression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_TypeOperand() -> __il::Gc<crate::System::Type>;
        }
    }
}
