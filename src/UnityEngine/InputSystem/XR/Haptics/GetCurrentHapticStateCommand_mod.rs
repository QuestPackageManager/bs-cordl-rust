use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+GetCurrentHapticStateCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "GetCurrentHapticStateCommand", feature = "UnityEngine+InputSystem+XR+Haptics+GetCurrentHapticStateCommand")]
    struct GetCurrentHapticStateCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn samplesQueued, set_samplesQueued: u32 = 0x8;
            safe fn samplesAvailable, set_samplesAvailable: u32 = 0xc;
        }
        consts {
            kSize: i32 = 16i32;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::XR::Haptics::GetCurrentHapticStateCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_currentState() -> crate::UnityEngine::InputSystem::XR::Haptics::HapticState;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
