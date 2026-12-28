use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+WarpMousePositionCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "WarpMousePositionCommand", feature = "UnityEngine+InputSystem+LowLevel+WarpMousePositionCommand")]
    struct WarpMousePositionCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn warpPositionInPlayerDisplaySpace, set_warpPositionInPlayerDisplaySpace: crate::UnityEngine::Vector2 = 0x8;
        }
        consts {
            kSize: i32 = 16i32;
        }
        methods {
            static fn Create(position: crate::UnityEngine::Vector2) -> crate::UnityEngine::InputSystem::LowLevel::WarpMousePositionCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
