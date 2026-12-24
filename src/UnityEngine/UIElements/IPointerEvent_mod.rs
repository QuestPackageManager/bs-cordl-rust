use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPointerEvent", feature = "UnityEngine+UIElements+IPointerEvent")]
    interface IPointerEvent, contract = IPointerEvent_Methods {
        methods {
            virtual(24) fn get_actionKey() -> bool;
            virtual(23) fn get_altKey() -> bool;
            virtual(12) fn get_altitudeAngle() -> f32;
            virtual(13) fn get_azimuthAngle() -> f32;
            virtual(3) fn get_button() -> i32;
            virtual(9) fn get_clickCount() -> i32;
            virtual(22) fn get_commandKey() -> bool;
            virtual(21) fn get_ctrlKey() -> bool;
            virtual(7) fn get_deltaPosition() -> crate::UnityEngine::Vector3;
            virtual(8) fn get_deltaTime() -> f32;
            virtual(2) fn get_isPrimary() -> bool;
            virtual(6) fn get_localPosition() -> crate::UnityEngine::Vector3;
            virtual(19) fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            virtual(16) fn get_penStatus() -> crate::UnityEngine::PenStatus;
            virtual(0) fn get_pointerId() -> i32;
            virtual(1) fn get_pointerType() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_position() -> crate::UnityEngine::Vector3;
            virtual(4) fn get_pressedButtons() -> i32;
            virtual(10) fn get_pressure() -> f32;
            virtual(17) fn get_radius() -> crate::UnityEngine::Vector2;
            virtual(18) fn get_radiusVariance() -> crate::UnityEngine::Vector2;
            virtual(20) fn get_shiftKey() -> bool;
            virtual(11) fn get_tangentialPressure() -> f32;
            virtual(15) fn get_tilt() -> crate::UnityEngine::Vector2;
            virtual(14) fn get_twist() -> f32;
        }
    }
}
