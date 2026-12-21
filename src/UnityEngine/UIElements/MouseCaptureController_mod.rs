use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseCaptureController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseCaptureController", feature = "UnityEngine+UIElements+MouseCaptureController")]
    class MouseCaptureController: __il::Il2CppObject {
        methods {
            static fn CaptureMouse(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            static fn HasMouseCapture(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>) -> bool;
        }
    }
}
