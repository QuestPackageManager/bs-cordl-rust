use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+PenState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "PenState", feature = "UnityEngine+InputSystem+LowLevel+PenState")]
    struct PenState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<36, u32>,
        }
        accessors {
            safe fn position, set_position: crate::UnityEngine::Vector2 = 0x0;
            safe fn delta, set_delta: crate::UnityEngine::Vector2 = 0x8;
            safe fn tilt, set_tilt: crate::UnityEngine::Vector2 = 0x10;
            safe fn pressure, set_pressure: f32 = 0x18;
            safe fn twist, set_twist: f32 = 0x1c;
            safe fn buttons, set_buttons: u16 = 0x20;
            safe fn displayIndex, set_displayIndex: u16 = 0x22;
        }
        methods {
            inst fn WithButton(button: crate::UnityEngine::InputSystem::PenButton, state: bool) -> crate::UnityEngine::InputSystem::LowLevel::PenState;
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
