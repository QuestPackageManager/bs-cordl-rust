use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DualMotorRumbleCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DualMotorRumbleCommand", feature = "UnityEngine+InputSystem+LowLevel+DualMotorRumbleCommand")]
    struct DualMotorRumbleCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn lowFrequencyMotorSpeed, set_lowFrequencyMotorSpeed: f32 = 0x8;
            safe fn highFrequencyMotorSpeed, set_highFrequencyMotorSpeed: f32 = 0xc;
        }
        consts {
            kSize: i32 = 16i32;
        }
        methods {
            static fn Create(lowFrequency: f32, highFrequency: f32) -> crate::UnityEngine::InputSystem::LowLevel::DualMotorRumbleCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
