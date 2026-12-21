use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+ConnectedPlayerAvatarPoseDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "ConnectedPlayerAvatarPoseDataProvider", feature = "BeatSaber+AvatarCore+ConnectedPlayerAvatarPoseDataProvider")]
    class ConnectedPlayerAvatarPoseDataProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarPoseDataProvider,
            crate::Zenject::ITickable,
        }
        fields {
            pub poseDidChangeEvent: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarPoseData>>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
            pub _avatarPoseRestriction: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseRestriction>,
            pub _currentPose: crate::BeatSaber::AvatarCore::AvatarPoseData,
        }
        methods {
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>, avatarPoseRestriction: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseRestriction>);
            inst fn Tick();
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>, avatarPoseRestriction: __il::Gc<crate::BeatSaber::AvatarCore::IAvatarPoseRestriction>) = ".ctor";
            inst fn add_poseDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarPoseData>>);
            inst fn get_currentPose() -> crate::BeatSaber::AvatarCore::AvatarPoseData;
            inst fn remove_poseDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarPoseData>>);
        }
    }
}
