use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+PenState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "PenState", feature = "UnityEngine+InputSystem+LowLevel+PenState")]
    struct PenState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<36, u32>,
        }
        methods {
            inst fn WithButton(button: crate::UnityEngine::InputSystem::PenButton, state: bool) -> crate::UnityEngine::InputSystem::LowLevel::PenState;
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
