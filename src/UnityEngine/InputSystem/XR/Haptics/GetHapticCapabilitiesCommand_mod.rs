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
