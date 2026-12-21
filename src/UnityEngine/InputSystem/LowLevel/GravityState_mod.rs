use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+GravityState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "GravityState", feature = "UnityEngine+InputSystem+LowLevel+GravityState")]
    struct GravityState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub gravity: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
