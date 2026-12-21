use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FocusInEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FocusInEvent", feature = "UnityEngine+UIElements+FocusInEvent")]
    class FocusInEvent: crate::UnityEngine::UIElements::FocusEventBase_1<__il::Gc<crate::UnityEngine::UIElements::FocusInEvent>> {
        methods {
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
