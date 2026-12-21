use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+FullConditionalExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "FullConditionalExpression", feature = "System+Linq+Expressions+FullConditionalExpression")]
    class FullConditionalExpression: crate::System::Linq::Expressions::ConditionalExpression {
        fields {
            pub _false: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(10) fn GetFalse() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn _ctor(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
        }
    }
}
