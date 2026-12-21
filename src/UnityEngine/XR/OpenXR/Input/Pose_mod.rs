use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+Pose")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "Pose", feature = "UnityEngine+XR+OpenXR+Input+Pose")]
    struct Pose {
        fields {
            pub _isTracked_k__BackingField: bool,
            pub _trackingState_k__BackingField: crate::UnityEngine::XR::InputTrackingState,
            pub _position_k__BackingField: crate::UnityEngine::Vector3,
            pub _rotation_k__BackingField: crate::UnityEngine::Quaternion,
            pub _velocity_k__BackingField: crate::UnityEngine::Vector3,
            pub _angularVelocity_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn get_angularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_isTracked() -> bool;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_trackingState() -> crate::UnityEngine::XR::InputTrackingState;
            inst fn get_velocity() -> crate::UnityEngine::Vector3;
            inst fn set_angularVelocity(value: crate::UnityEngine::Vector3);
            inst fn set_isTracked(value: bool);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
            inst fn set_trackingState(value: crate::UnityEngine::XR::InputTrackingState);
            inst fn set_velocity(value: crate::UnityEngine::Vector3);
        }
    }
}
