use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+BeatAvatarPoseController")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "BeatAvatarPoseController", feature = "BeatSaber+BeatAvatarSDK+BeatAvatarPoseController")]
    class BeatAvatarPoseController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _bodyTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _headBodyOffset: __il::Gc<crate::BeatSaber::BeatAvatarSDK::HeadBodyOffsetSO>,
        }
        methods {
            ctor fn New();
            inst fn UpdateBodyPosition();
            inst fn UpdateTransforms(headPosition: crate::UnityEngine::Vector3, leftHandPosition: crate::UnityEngine::Vector3, rightHandPosition: crate::UnityEngine::Vector3, headRotation: crate::UnityEngine::Quaternion, leftHandRotation: crate::UnityEngine::Quaternion, rightHandRotation: crate::UnityEngine::Quaternion);
            inst fn _ctor() = ".ctor";
            inst fn get_bodyWorldPosition() -> crate::UnityEngine::Vector3;
        }
    }
}
