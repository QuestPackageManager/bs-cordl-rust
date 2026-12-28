use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DisableDeviceCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DisableDeviceCommand", feature = "UnityEngine+InputSystem+LowLevel+DisableDeviceCommand")]
    struct DisableDeviceCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
        }
        consts {
            kSize: i32 = 8i32;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::DisableDeviceCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
