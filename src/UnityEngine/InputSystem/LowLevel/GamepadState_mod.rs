use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+GamepadState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "GamepadState", feature = "UnityEngine+InputSystem+LowLevel+GamepadState")]
    struct GamepadState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<28, u32>,
        }
        accessors {
            safe fn buttons, set_buttons: u32 = 0x0;
            safe fn leftStick, set_leftStick: crate::UnityEngine::Vector2 = 0x4;
            safe fn rightStick, set_rightStick: crate::UnityEngine::Vector2 = 0xc;
            safe fn leftTrigger, set_leftTrigger: f32 = 0x14;
            safe fn rightTrigger, set_rightTrigger: f32 = 0x18;
        }
        consts {
            ButtonEastShortDisplayName: &'static str = "B";
            ButtonNorthShortDisplayName: &'static str = "Y";
            ButtonSouthShortDisplayName: &'static str = "A";
            ButtonWestShortDisplayName: &'static str = "X";
        }
        methods {
            inst fn WithButton(button: crate::UnityEngine::InputSystem::LowLevel::GamepadButton, value: bool) -> crate::UnityEngine::InputSystem::LowLevel::GamepadState;
            inst fn _ctor(buttons: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::LowLevel::GamepadButton>>) = ".ctor";
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
