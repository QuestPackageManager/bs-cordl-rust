use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+SetIMECursorPositionCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "SetIMECursorPositionCommand", feature = "UnityEngine+InputSystem+LowLevel+SetIMECursorPositionCommand")]
    struct SetIMECursorPositionCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn m_Position, set_m_Position: crate::UnityEngine::Vector2 = 0x8;
        }
        consts {
            kSize: i32 = 16i32;
        }
        methods {
            static fn Create(cursorPosition: crate::UnityEngine::Vector2) -> crate::UnityEngine::InputSystem::LowLevel::SetIMECursorPositionCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_position() -> crate::UnityEngine::Vector2;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
