use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+BaseInput")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "BaseInput", feature = "UnityEngine+EventSystems+BaseInput")]
    class BaseInput: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        methods {
            virtual(32) fn GetAxisRaw(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(33) fn GetButtonDown(buttonName: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(25) fn GetMouseButton(button: i32) -> bool;
            virtual(23) fn GetMouseButtonDown(button: i32) -> bool;
            virtual(24) fn GetMouseButtonUp(button: i32) -> bool;
            virtual(31) fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(20) fn get_compositionCursorPos() -> crate::UnityEngine::Vector2;
            virtual(17) fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_imeCompositionMode() -> crate::UnityEngine::IMECompositionMode;
            virtual(26) fn get_mousePosition() -> crate::UnityEngine::Vector2;
            virtual(22) fn get_mousePresent() -> bool;
            virtual(27) fn get_mouseScrollDelta() -> crate::UnityEngine::Vector2;
            virtual(28) fn get_mouseScrollDeltaPerTick() -> f32;
            virtual(30) fn get_touchCount() -> i32;
            virtual(29) fn get_touchSupported() -> bool;
            virtual(21) fn set_compositionCursorPos(value: crate::UnityEngine::Vector2);
            virtual(19) fn set_imeCompositionMode(value: crate::UnityEngine::IMECompositionMode);
        }
    }
}
