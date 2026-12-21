use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+TypeRestriction")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/TypeRestriction", feature = "System+Dynamic+BindingRestrictions+TypeRestriction")]
    class BindingRestrictions_TypeRestriction: crate::System::Dynamic::BindingRestrictions {
        fields {
            pub _expression: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _type: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(4) fn GetExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
