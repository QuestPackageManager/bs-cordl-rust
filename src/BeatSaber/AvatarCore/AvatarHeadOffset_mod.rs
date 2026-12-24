use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarHeadOffset")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarHeadOffset", feature = "BeatSaber+AvatarCore+AvatarHeadOffset")]
    class AvatarHeadOffset: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _positionOffset: crate::UnityEngine::Vector3,
            pub _avatarPoseController: __il::Gc<crate::BeatSaber::AvatarCore::MultiplayerAvatarPoseController>,
        }
        methods {
            inst fn HandleMultiplayerAvatarPoseControllerDidUpdatePose(headLocalPosition: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
