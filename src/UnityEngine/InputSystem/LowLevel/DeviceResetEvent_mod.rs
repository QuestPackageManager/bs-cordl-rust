use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DeviceResetEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DeviceResetEvent", feature = "UnityEngine+InputSystem+LowLevel+DeviceResetEvent")]
    struct DeviceResetEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        accessors {
            unsafe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
            unsafe fn hardReset, set_hardReset: bool = 0x8;
        }
        consts {
            Type: i32 = 1146245972i32;
        }
        methods {
            static fn Create(deviceId: i32, hardReset: bool, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::DeviceResetEvent;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
