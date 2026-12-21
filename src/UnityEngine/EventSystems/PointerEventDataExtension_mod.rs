use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+PointerEventDataExtension")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "PointerEventDataExtension", feature = "UnityEngine+EventSystems+PointerEventDataExtension")]
    class PointerEventDataExtension: __il::Il2CppObject {
        methods {
            static fn GetRay(pointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> crate::UnityEngine::Ray;
            static fn GetSwipeStart(pointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> crate::UnityEngine::Vector2;
            static fn IsVRPointer(pointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            static fn SetSwipeStart(pointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, start: crate::UnityEngine::Vector2);
        }
    }
}
