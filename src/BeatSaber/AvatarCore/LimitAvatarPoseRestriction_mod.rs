use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+LimitAvatarPoseRestriction")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "LimitAvatarPoseRestriction", feature = "BeatSaber+AvatarCore+LimitAvatarPoseRestriction")]
    class LimitAvatarPoseRestriction: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarPoseRestriction,
        }
        fields {
            pub _parameters: __il::Gc<crate::BeatSaber::AvatarCore::LimitAvatarPoseRestriction_Parameters>,
        }
        types {
            #[cfg(feature = "BeatSaber+AvatarCore+LimitAvatarPoseRestriction+Parameters")]
            pub Parameters = crate::BeatSaber::AvatarCore::LimitAvatarPoseRestriction_Parameters;
        }
        methods {
            inst fn LimitHandPositionRelativeToHead(handPosition: crate::UnityEngine::Vector3, headCenter: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn RestrictPose(headRotation: crate::UnityEngine::Quaternion, headPosition: crate::UnityEngine::Vector3, leftHandPosition: crate::UnityEngine::Vector3, rightHandPosition: crate::UnityEngine::Vector3, newHeadPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newLeftHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, newRightHandPosition: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+LimitAvatarPoseRestriction+Parameters")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "LimitAvatarPoseRestriction/Parameters", feature = "BeatSaber+AvatarCore+LimitAvatarPoseRestriction+Parameters")]
    class LimitAvatarPoseRestriction_Parameters: __il::Il2CppObject {
        fields {
            pub maxHeadSquareDistanceFromCenter: f32,
            pub minHeadYPos: f32,
            pub maxHeadYPos: f32,
            pub minHandXZSquareDistanceFromHeadCenter: f32,
            pub maxHandXZSquareDistanceFromHeadCenter: f32,
            pub minHandYDistanceFromHeadCenter: f32,
            pub maxHandYDistanceFromHeadCenter: f32,
            pub forceHeadPosition: bool,
            pub centerHeadOffset: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
