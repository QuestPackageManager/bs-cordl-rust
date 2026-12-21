use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreditsScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "CreditsScenesTransitionSetupData", feature = "CreditsScenesTransitionSetupData")]
    class CreditsScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>>>,
        }
        methods {
            inst fn Finish();
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupData>>>);
        }
    }
}
