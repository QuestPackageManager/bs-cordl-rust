use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+NoAvatarPoseRestriction")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "NoAvatarPoseRestriction", feature = "BeatSaber+AvatarCore+NoAvatarPoseRestriction")]
    class NoAvatarPoseRestriction: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarPoseRestriction,
        }
        methods {
            ctor fn New();
            inst fn RestrictPose(headRotation: crate::UnityEngine::Quaternion, headPosition: crate::UnityEngine::Vector3, leftHandPosition: crate::UnityEngine::Vector3, rightHandPosition: crate::UnityEngine::Vector3, newHeadPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newLeftHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newRightHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn _ctor() = ".ctor";
        }
    }
}
