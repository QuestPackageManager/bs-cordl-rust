use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+PoseState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "PoseState", feature = "UnityEngine+InputSystem+XR+PoseState")]
    struct PoseState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<60, u32>,
        }
        consts {
            kSizeInBytes: i32 = 60i32;
        }
        methods {
            inst fn _ctor(isTracked: bool, trackingState: crate::UnityEngine::XR::InputTrackingState, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, velocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
