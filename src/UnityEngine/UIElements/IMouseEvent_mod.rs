use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMouseEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMouseEvent", feature = "UnityEngine+UIElements+IMouseEvent")]
    interface IMouseEvent, contract = IMouseEvent_Methods {
        methods {
            virtual(5) fn get_button() -> i32;
            virtual(4) fn get_clickCount() -> i32;
            virtual(2) fn get_localMousePosition() -> crate::UnityEngine::Vector2;
            virtual(0) fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            virtual(3) fn get_mouseDelta() -> crate::UnityEngine::Vector2;
            virtual(1) fn get_mousePosition() -> crate::UnityEngine::Vector2;
            virtual(6) fn get_pressedButtons() -> i32;
        }
    }
}
