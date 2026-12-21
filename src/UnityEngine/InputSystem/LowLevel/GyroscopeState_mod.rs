use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+GyroscopeState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "GyroscopeState", feature = "UnityEngine+InputSystem+LowLevel+GyroscopeState")]
    struct GyroscopeState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub angularVelocity: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
