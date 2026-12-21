use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseEventsHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseEventsHelper", feature = "UnityEngine+UIElements+MouseEventsHelper")]
    class MouseEventsHelper: __il::Il2CppObject {
        methods {
            static fn SendEnterLeave<TLeaveEvent, TEnterEvent>(previousTopElementUnderMouse: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, currentTopElementUnderMouse: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>, mousePosition: crate::UnityEngine::Vector2);
            static fn SendMouseOverMouseOut(previousTopElementUnderMouse: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, currentTopElementUnderMouse: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>, mousePosition: crate::UnityEngine::Vector2);
        }
    }
}
