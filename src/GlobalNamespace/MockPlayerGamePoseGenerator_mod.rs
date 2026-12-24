use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerGamePoseGenerator")]
cordl_type! {
    #[il2cpp("", "MockPlayerGamePoseGenerator", feature = "MockPlayerGamePoseGenerator")]
    class MockPlayerGamePoseGenerator: __il::Il2CppObject, contract = MockPlayerGamePoseGenerator_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub leftHanded: bool,
            pub mockNodePoseSyncStateSender: __il::Gc<crate::GlobalNamespace::MockNodePoseSyncStateSender>,
            pub mockScoreSyncStateSender: __il::Gc<crate::GlobalNamespace::MockScoreSyncStateSender>,
        }
        methods {
            static fn CreateEmptyLevelCompletionResults(levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType) -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            virtual(5) fn Dispose();
            abstract(6) fn Init(introStartTime: i64, beatmapData: __il::Gc<crate::GlobalNamespace::MockBeatmapData>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, onSongFinished: __il::Gc<crate::System::Action>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, leftHanded: bool);
            virtual(8) fn SimulateFail();
            inst fn SimulateGiveUp();
            abstract(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, leftHanded: bool) = ".ctor";
        }
    }
}
