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
        accessors {
            safe fn isTracked, set_isTracked: bool = 0x0;
            safe fn trackingState, set_trackingState: crate::UnityEngine::XR::InputTrackingState = 0x4;
            safe fn position, set_position: crate::UnityEngine::Vector3 = 0x8;
            safe fn rotation, set_rotation: crate::UnityEngine::Quaternion = 0x14;
            safe fn velocity, set_velocity: crate::UnityEngine::Vector3 = 0x24;
            safe fn angularVelocity, set_angularVelocity: crate::UnityEngine::Vector3 = 0x30;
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
