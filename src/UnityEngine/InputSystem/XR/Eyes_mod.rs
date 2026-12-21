use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Eyes")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "Eyes", feature = "UnityEngine+InputSystem+XR+Eyes")]
    struct Eyes {
        fields {
            pub m_LeftEyePosition: crate::UnityEngine::Vector3,
            pub m_LeftEyeRotation: crate::UnityEngine::Quaternion,
            pub m_RightEyePosition: crate::UnityEngine::Vector3,
            pub m_RightEyeRotation: crate::UnityEngine::Quaternion,
            pub m_FixationPoint: crate::UnityEngine::Vector3,
            pub m_LeftEyeOpenAmount: f32,
            pub m_RightEyeOpenAmount: f32,
        }
        methods {
            inst fn get_fixationPoint() -> crate::UnityEngine::Vector3;
            inst fn get_leftEyeOpenAmount() -> f32;
            inst fn get_leftEyePosition() -> crate::UnityEngine::Vector3;
            inst fn get_leftEyeRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_rightEyeOpenAmount() -> f32;
            inst fn get_rightEyePosition() -> crate::UnityEngine::Vector3;
            inst fn get_rightEyeRotation() -> crate::UnityEngine::Quaternion;
            inst fn set_fixationPoint(value: crate::UnityEngine::Vector3);
            inst fn set_leftEyeOpenAmount(value: f32);
            inst fn set_leftEyePosition(value: crate::UnityEngine::Vector3);
            inst fn set_leftEyeRotation(value: crate::UnityEngine::Quaternion);
            inst fn set_rightEyeOpenAmount(value: f32);
            inst fn set_rightEyePosition(value: crate::UnityEngine::Vector3);
            inst fn set_rightEyeRotation(value: crate::UnityEngine::Quaternion);
        }
    }
}
