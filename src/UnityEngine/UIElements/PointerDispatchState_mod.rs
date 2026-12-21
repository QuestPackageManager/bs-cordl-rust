use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDispatchState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDispatchState", feature = "UnityEngine+UIElements+PointerDispatchState")]
    class PointerDispatchState: __il::Il2CppObject {
        fields {
            pub m_PendingPointerCapture: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::IEventHandler>>>,
            pub m_PointerCapture: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::IEventHandler>>>,
            pub m_ShouldSendCompatibilityMouseEvents: __il::Gc<__il::Il2CppArray<bool>>,
        }
        methods {
            inst fn ActivateCompatibilityMouseEvents(pointerId: i32);
            inst fn CapturePointer(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32);
            inst fn GetCapturingElement(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn HasPointerCapture(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32) -> bool;
            ctor fn New();
            inst fn PreventCompatibilityMouseEvents(pointerId: i32);
            inst fn ProcessPointerCapture(pointerId: i32);
            inst fn ReleasePointer_IEventHandler_i32_1(handler: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32) = "ReleasePointer";
            inst fn ReleasePointer_i32_0(pointerId: i32) = "ReleasePointer";
            inst fn Reset();
            inst fn ShouldSendCompatibilityMouseEvents(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
