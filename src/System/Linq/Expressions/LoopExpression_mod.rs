use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+LoopExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "LoopExpression", feature = "System+Linq+Expressions+LoopExpression")]
    class LoopExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Body_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _BreakLabel_k__BackingField: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
            pub _ContinueLabel_k__BackingField: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(body: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_break: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, _cordl_continue: __il::Gc<crate::System::Linq::Expressions::LabelTarget>);
            inst fn Update(breakLabel: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, continueLabel: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, body: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::LoopExpression>;
            inst fn _ctor(body: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_break: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, _cordl_continue: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_BreakLabel() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
            inst fn get_ContinueLabel() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
