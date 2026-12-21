use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerLobbyPoseGeneratorMirror")]
cordl_type! {
    #[il2cpp("", "MockPlayerLobbyPoseGeneratorMirror", feature = "MockPlayerLobbyPoseGeneratorMirror")]
    class MockPlayerLobbyPoseGeneratorMirror: crate::GlobalNamespace::MockPlayerLobbyPoseGenerator {
        fields {
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>,
            pub _mirroredPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>,
        }
        methods {
            virtual(5) fn Dispose();
            inst fn FindPlayerToMirror();
            inst fn HandleOptionalAvatarDataReceived(optionalAvatarDataPacket: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket>, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            virtual(6) fn Init();
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>);
            virtual(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>) = ".ctor";
        }
    }
}
