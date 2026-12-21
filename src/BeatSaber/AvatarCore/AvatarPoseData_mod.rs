use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarPoseData")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarPoseData", feature = "BeatSaber+AvatarCore+AvatarPoseData")]
    struct AvatarPoseData {
        fields {
            pub headPose: crate::UnityEngine::Pose,
            pub leftHandPose: crate::UnityEngine::Pose,
            pub rightHandPose: crate::UnityEngine::Pose,
        }
        methods {
            inst fn _ctor(headPose: crate::UnityEngine::Pose, leftHandPose: crate::UnityEngine::Pose, rightHandPose: crate::UnityEngine::Pose) = ".ctor";
        }
    }
}
