use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerEventHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerEventHelper", feature = "UnityEngine+UIElements+PointerEventHelper")]
    class PointerEventHelper: __il::Il2CppObject {
        methods {
            static fn GetPooled(eventType: crate::UnityEngine::EventType, mousePosition: crate::UnityEngine::Vector3, delta: crate::UnityEngine::Vector2, button: i32, clickCount: i32, modifiers: crate::UnityEngine::EventModifiers, displayIndex: i32) -> __il::Gc<crate::UnityEngine::UIElements::EventBase>;
        }
    }
}
