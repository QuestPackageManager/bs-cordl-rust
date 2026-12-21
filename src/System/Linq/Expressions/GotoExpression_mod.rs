use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+GotoExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "GotoExpression", feature = "System+Linq+Expressions+GotoExpression")]
    class GotoExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Value_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Target_k__BackingField: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
            pub _Kind_k__BackingField: crate::System::Linq::Expressions::GotoExpressionKind,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(kind: crate::System::Linq::Expressions::GotoExpressionKind, target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn Update(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::GotoExpression>;
            inst fn _ctor(kind: crate::System::Linq::Expressions::GotoExpressionKind, target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, value: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Kind() -> crate::System::Linq::Expressions::GotoExpressionKind;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Target() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_Value() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
        }
    }
}
