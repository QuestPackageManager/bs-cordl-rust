use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IMECompositionEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IMECompositionEvent", feature = "UnityEngine+InputSystem+LowLevel+IMECompositionEvent")]
    struct IMECompositionEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<152, u32>,
        }
        accessors {
            safe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
            safe fn compositionString, set_compositionString: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString = 0x14;
        }
        consts {
            Type: i32 = 1229800787i32;
            kIMECharBufferSize: i32 = 64i32;
        }
        methods {
            static fn Create(deviceId: i32, compositionString: __il::Gc<__il::Il2CppString>, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::IMECompositionEvent;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
