use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerGamePoseGeneratorMirror")]
cordl_type! {
    #[il2cpp("", "MockPlayerGamePoseGeneratorMirror", feature = "MockPlayerGamePoseGeneratorMirror")]
    class MockPlayerGamePoseGeneratorMirror: crate::GlobalNamespace::MockPlayerGamePoseGenerator {
        fields {
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>,
            pub _mirroredPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>,
            pub _onSongFinished: __il::Gc<crate::System::Action>,
        }
        methods {
            virtual(5) fn Dispose();
            inst fn FindPlayerToMirror();
            inst fn HandleLevelFinished(userId: __il::Gc<__il::Il2CppString>, results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn HandleNoteWasCut(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteCutInfo: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            inst fn HandleNoteWasMissed(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteMissInfo: __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>);
            inst fn HandleNoteWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            inst fn HandleObstacleWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, obstacleSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            inst fn HandleOptionalAvatarDataReceived(optionalAvatarDataPacket: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket>, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleScoreSyncStateUpdate(nodePose: __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>, player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleSliderWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, sliderSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            virtual(6) fn Init(introStartTime: i64, beatmapData: __il::Gc<crate::GlobalNamespace::MockBeatmapData>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, onSongFinished: __il::Gc<crate::System::Action>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, leftHanded: bool, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>);
            virtual(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, leftHanded: bool, nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>) = ".ctor";
        }
    }
}
