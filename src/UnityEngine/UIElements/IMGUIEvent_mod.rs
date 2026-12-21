use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIEvent", feature = "UnityEngine+UIElements+IMGUIEvent")]
    class IMGUIEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::IMGUIEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> __il::Gc<crate::UnityEngine::UIElements::IMGUIEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
