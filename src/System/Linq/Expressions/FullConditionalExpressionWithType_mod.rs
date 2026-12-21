use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+FullConditionalExpressionWithType")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "FullConditionalExpressionWithType", feature = "System+Linq+Expressions+FullConditionalExpressionWithType")]
    class FullConditionalExpressionWithType: crate::System::Linq::Expressions::FullConditionalExpression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(test: __il::Gc<crate::System::Linq::Expressions::Expression>, ifTrue: __il::Gc<crate::System::Linq::Expressions::Expression>, ifFalse: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
