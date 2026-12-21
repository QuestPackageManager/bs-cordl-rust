use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+AttitudeState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "AttitudeState", feature = "UnityEngine+InputSystem+LowLevel+AttitudeState")]
    struct AttitudeState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub attitude: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
