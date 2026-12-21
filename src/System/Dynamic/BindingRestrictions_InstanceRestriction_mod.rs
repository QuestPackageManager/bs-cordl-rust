use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+InstanceRestriction")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/InstanceRestriction", feature = "System+Dynamic+BindingRestrictions+InstanceRestriction")]
    class BindingRestrictions_InstanceRestriction: crate::System::Dynamic::BindingRestrictions {
        fields {
            pub _expression: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _instance: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(4) fn GetExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>, instance: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>, instance: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
