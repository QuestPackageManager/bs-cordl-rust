use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+CustomRestriction")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/CustomRestriction", feature = "System+Dynamic+BindingRestrictions+CustomRestriction")]
    class BindingRestrictions_CustomRestriction: crate::System::Dynamic::BindingRestrictions {
        fields {
            pub _expression: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(4) fn GetExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
        }
    }
}
