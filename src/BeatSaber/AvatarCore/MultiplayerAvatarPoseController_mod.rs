use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+MultiplayerAvatarPoseController")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "MultiplayerAvatarPoseController", feature = "BeatSaber+AvatarCore+MultiplayerAvatarPoseController")]
    class MultiplayerAvatarPoseController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _leftSaberTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightSaberTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
            pub _avatarPoseRestriction: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseRestriction>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub didUpdatePoseEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_didUpdatePoseEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>);
            inst fn get_leftHandTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_rightHandTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn remove_didUpdatePoseEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>);
            inst fn set_connectedPlayer(value: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
        }
    }
}
