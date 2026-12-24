use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IGameplayRpcManager")]
cordl_type! {
    #[il2cpp("", "IGameplayRpcManager", feature = "IGameplayRpcManager")]
    interface IGameplayRpcManager, contract = IGameplayRpcManager_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(39) fn GetGameplaySceneReady();
            virtual(43) fn GetGameplaySongReady();
            virtual(46) fn LevelFinished(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            virtual(36) fn NoteCut(songTime: f32, noteCutInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            virtual(35) fn NoteMissed(songTime: f32, noteMissInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>);
            virtual(32) fn NoteSpawned(songTime: f32, noteSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            virtual(33) fn ObstacleSpawned(songTime: f32, obstacleSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            virtual(44) fn RequestReturnToMenu();
            virtual(45) fn ReturnToMenu();
            virtual(38) fn SetGameplaySceneReady(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            virtual(37) fn SetGameplaySceneSyncFinished(playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            virtual(42) fn SetGameplaySongReady();
            virtual(40) fn SetPlayerDidConnectLate(userId: __il::Gc<__il::Il2CppString>, playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            virtual(41) fn SetSongStartTime(startTime: i64);
            virtual(34) fn SliderSpawned(songTime: f32, sliderSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            virtual(6) fn add_getGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(12) fn add_getGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(20) fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            virtual(28) fn add_noteWasCutEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            virtual(30) fn add_noteWasMissedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            virtual(22) fn add_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            virtual(24) fn add_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            virtual(16) fn add_requestReturnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(18) fn add_returnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(4) fn add_setGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
            virtual(2) fn add_setGameplaySceneSyncFinishedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            virtual(10) fn add_setGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(8) fn add_setPlayerDidConnectLateEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            virtual(14) fn add_setSongStartTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(26) fn add_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            virtual(0) fn get_enabled() -> bool;
            virtual(7) fn remove_getGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(13) fn remove_getGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(21) fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            virtual(29) fn remove_noteWasCutEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            virtual(31) fn remove_noteWasMissedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            virtual(23) fn remove_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            virtual(25) fn remove_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            virtual(17) fn remove_requestReturnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(19) fn remove_returnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(5) fn remove_setGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
            virtual(3) fn remove_setGameplaySceneSyncFinishedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            virtual(11) fn remove_setGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            virtual(9) fn remove_setPlayerDidConnectLateEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            virtual(15) fn remove_setSongStartTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            virtual(27) fn remove_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            virtual(1) fn set_enabled(value: bool);
        }
    }
}
