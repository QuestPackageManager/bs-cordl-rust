use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseCaptureOutEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseCaptureOutEvent", feature = "UnityEngine+UIElements+MouseCaptureOutEvent")]
    class MouseCaptureOutEvent: crate::UnityEngine::UIElements::MouseCaptureEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseCaptureOutEvent>> {
        methods {
            ctor fn New();
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
