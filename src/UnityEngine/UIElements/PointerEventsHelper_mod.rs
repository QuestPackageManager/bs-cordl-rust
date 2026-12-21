use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerEventsHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerEventsHelper", feature = "UnityEngine+UIElements+PointerEventsHelper")]
    class PointerEventsHelper: __il::Il2CppObject {
        methods {
            static fn SendEnterLeave<TLeaveEvent, TEnterEvent>(previousTopElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, currentTopElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, position: crate::UnityEngine::Vector2, pointerId: i32);
            static fn SendOverOut(previousTopElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, currentTopElementUnderPointer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, position: crate::UnityEngine::Vector2, pointerId: i32);
        }
    }
}
