use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+PointerState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "PointerState", feature = "UnityEngine+InputSystem+LowLevel+PointerState")]
    struct PointerState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub pointerId: u32,
            pub position: crate::UnityEngine::Vector2,
            pub delta: crate::UnityEngine::Vector2,
            pub pressure: f32,
            pub radius: crate::UnityEngine::Vector2,
            pub buttons: u16,
            pub displayIndex: u16,
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
