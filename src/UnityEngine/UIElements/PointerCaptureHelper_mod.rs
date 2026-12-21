use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerCaptureHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerCaptureHelper", feature = "UnityEngine+UIElements+PointerCaptureHelper")]
    class PointerCaptureHelper: __il::Il2CppObject {
        methods {
            static fn ActivateCompatibilityMouseEvents(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, pointerId: i32);
            static fn CapturePointer(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32);
            static fn GetCapturingElement(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            static fn GetStateFor(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>) -> __il::Gc<crate::UnityEngine::UIElements::PointerDispatchState>;
            static fn HasPointerCapture(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32) -> bool;
            static fn PreventCompatibilityMouseEvents(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, pointerId: i32);
            static fn ProcessPointerCapture(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, pointerId: i32);
            static fn ReleasePointer_IEventHandler0(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32) = "ReleasePointer";
            static fn ReleasePointer_IPanel1(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, pointerId: i32) = "ReleasePointer";
            static fn ShouldSendCompatibilityMouseEvents(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
        }
    }
}
