use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TextEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TextEvent", feature = "UnityEngine+InputSystem+LowLevel+TextEvent")]
    struct TextEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u32>,
        }
        accessors {
            safe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
            safe fn character, set_character: i32 = 0x14;
        }
        consts {
            Type: i32 = 1413830740i32;
        }
        methods {
            static fn Create_Il2CppChar0(deviceId: i32, character: __il::Il2CppChar, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::TextEvent = "Create";
            static fn Create_i32_1(deviceId: i32, character: i32, _cordl_time: f64) -> crate::UnityEngine::InputSystem::LowLevel::TextEvent = "Create";
            static fn From(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
