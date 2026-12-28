use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DeviceConfigurationEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DeviceConfigurationEvent", feature = "UnityEngine+InputSystem+LowLevel+DeviceConfigurationEvent")]
    struct DeviceConfigurationEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        accessors {
            safe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
        }
        consts {
            Type: i32 = 1145259591i32;
        }
        methods {
            static fn Create(deviceId: i32, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::DeviceConfigurationEvent;
            inst fn ToEventPtr() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
