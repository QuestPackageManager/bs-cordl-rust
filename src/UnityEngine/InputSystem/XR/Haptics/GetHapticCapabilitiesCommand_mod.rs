use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+GetHapticCapabilitiesCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "GetHapticCapabilitiesCommand", feature = "UnityEngine+InputSystem+XR+Haptics+GetHapticCapabilitiesCommand")]
    struct GetHapticCapabilitiesCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<28, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn numChannels, set_numChannels: u32 = 0x8;
            safe fn supportsImpulse, set_supportsImpulse: bool = 0xc;
            safe fn supportsBuffer, set_supportsBuffer: bool = 0xd;
            safe fn frequencyHz, set_frequencyHz: u32 = 0x10;
            safe fn maxBufferSize, set_maxBufferSize: u32 = 0x14;
            safe fn optimalBufferSize, set_optimalBufferSize: u32 = 0x18;
        }
        consts {
            kSize: i32 = 28i32;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::XR::Haptics::GetHapticCapabilitiesCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_capabilities() -> crate::UnityEngine::InputSystem::XR::Haptics::HapticCapabilities;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
