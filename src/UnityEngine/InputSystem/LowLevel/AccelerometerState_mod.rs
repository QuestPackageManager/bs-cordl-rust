use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+AccelerometerState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "AccelerometerState", feature = "UnityEngine+InputSystem+LowLevel+AccelerometerState")]
    struct AccelerometerState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub acceleration: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
