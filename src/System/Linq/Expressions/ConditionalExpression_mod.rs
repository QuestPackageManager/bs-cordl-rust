use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ConditionalExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ConditionalExpression", feature = "System+Linq+Expressions+ConditionalExpression")]
    class ConditionalExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Test_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _IfTrue_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(10) fn GetFalse() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn Make(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>;
            ctor fn New(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn Update(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>;
            inst fn _ctor(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_IfFalse() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_IfTrue() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Test() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(5) fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
