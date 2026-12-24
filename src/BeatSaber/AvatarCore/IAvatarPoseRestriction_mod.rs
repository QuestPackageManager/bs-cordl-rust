use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarPoseRestriction")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarPoseRestriction", feature = "BeatSaber+AvatarCore+IAvatarPoseRestriction")]
    interface IAvatarPoseRestriction, contract = IAvatarPoseRestriction_Methods {
        methods {
            virtual(0) fn RestrictPose(headRotation: crate::UnityEngine::Quaternion, headPosition: crate::UnityEngine::Vector3, leftHandPosition: crate::UnityEngine::Vector3, rightHandPosition: crate::UnityEngine::Vector3, newHeadPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newLeftHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newRightHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>);
        }
    }
}
