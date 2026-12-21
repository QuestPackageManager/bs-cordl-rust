use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreditsScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "CreditsScenesTransitionSetupDataSO", feature = "CreditsScenesTransitionSetupDataSO")]
    class CreditsScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>>>,
        }
        methods {
            inst fn Finish();
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>>>);
        }
    }
}
