use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+BindingRestrictions+MergedRestriction")]
cordl_type! {
    #[il2cpp("System.Dynamic", "BindingRestrictions/MergedRestriction", feature = "System+Dynamic+BindingRestrictions+MergedRestriction")]
    class BindingRestrictions_MergedRestriction: crate::System::Dynamic::BindingRestrictions {
        fields {
            pub Left: __il::Gc<crate::System::Dynamic::BindingRestrictions>,
            pub Right: __il::Gc<crate::System::Dynamic::BindingRestrictions>,
        }
        methods {
            virtual(4) fn GetExpression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(left: __il::Gc<crate::System::Dynamic::BindingRestrictions>, right: __il::Gc<crate::System::Dynamic::BindingRestrictions>);
            inst fn _ctor(left: __il::Gc<crate::System::Dynamic::BindingRestrictions>, right: __il::Gc<crate::System::Dynamic::BindingRestrictions>) = ".ctor";
        }
    }
}
