use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayRpcManager")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager", feature = "GameplayRpcManager")]
    class GameplayRpcManager: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IGameplayRpcManager,
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _rpcHandler: __il::Gc<crate::GlobalNamespace::RpcHandler_3<crate::GlobalNamespace::NetworkMessageType, crate::GlobalNamespace::GameplayRpcManager_RpcType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub setGameplaySceneSyncFinishedEvent: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>,
            pub setGameplaySceneReadyEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>,
            pub getGameplaySceneReadyEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setPlayerDidConnectLateEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>,
            pub setGameplaySongReadyEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub getGameplaySongReadyEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub setSongStartTimeEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>,
            pub noteWasSpawnedEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>,
            pub obstacleWasSpawnedEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>,
            pub sliderWasSpawnedEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>,
            pub noteWasCutEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>,
            pub noteWasMissedEvent: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>,
            pub levelFinishedEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub returnToMenuEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub requestReturnToMenuEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            kGameplayState: &'static str = "in_gameplay";
        }
        types {
            #[cfg(feature = "GameplayRpcManager+GetGameplaySceneReadyRpc")]
            pub GetGameplaySceneReadyRpc = crate::GlobalNamespace::GameplayRpcManager_GetGameplaySceneReadyRpc;
            #[cfg(feature = "GameplayRpcManager+GetGameplaySongReadyRpc")]
            pub GetGameplaySongReadyRpc = crate::GlobalNamespace::GameplayRpcManager_GetGameplaySongReadyRpc;
            #[cfg(feature = "GameplayRpcManager+LevelFinishedRpc")]
            pub LevelFinishedRpc = crate::GlobalNamespace::GameplayRpcManager_LevelFinishedRpc;
            #[cfg(feature = "GameplayRpcManager+NoteCutRpc")]
            pub NoteCutRpc = crate::GlobalNamespace::GameplayRpcManager_NoteCutRpc;
            #[cfg(feature = "GameplayRpcManager+NoteMissedRpc")]
            pub NoteMissedRpc = crate::GlobalNamespace::GameplayRpcManager_NoteMissedRpc;
            #[cfg(feature = "GameplayRpcManager+NoteSpawnedRpc")]
            pub NoteSpawnedRpc = crate::GlobalNamespace::GameplayRpcManager_NoteSpawnedRpc;
            #[cfg(feature = "GameplayRpcManager+ObstacleSpawnedRpc")]
            pub ObstacleSpawnedRpc = crate::GlobalNamespace::GameplayRpcManager_ObstacleSpawnedRpc;
            #[cfg(feature = "GameplayRpcManager+RequestReturnToMenuRpc")]
            pub RequestReturnToMenuRpc = crate::GlobalNamespace::GameplayRpcManager_RequestReturnToMenuRpc;
            #[cfg(feature = "GameplayRpcManager+ReturnToMenuRpc")]
            pub ReturnToMenuRpc = crate::GlobalNamespace::GameplayRpcManager_ReturnToMenuRpc;
            #[cfg(feature = "GameplayRpcManager+RpcType")]
            pub RpcType = crate::GlobalNamespace::GameplayRpcManager_RpcType;
            #[cfg(feature = "GameplayRpcManager+SetGameplaySceneReadyRpc")]
            pub SetGameplaySceneReadyRpc = crate::GlobalNamespace::GameplayRpcManager_SetGameplaySceneReadyRpc;
            #[cfg(feature = "GameplayRpcManager+SetGameplaySceneSyncFinishedRpc")]
            pub SetGameplaySceneSyncFinishedRpc = crate::GlobalNamespace::GameplayRpcManager_SetGameplaySceneSyncFinishedRpc;
            #[cfg(feature = "GameplayRpcManager+SetGameplaySongReadyRpc")]
            pub SetGameplaySongReadyRpc = crate::GlobalNamespace::GameplayRpcManager_SetGameplaySongReadyRpc;
            #[cfg(feature = "GameplayRpcManager+SetPlayerDidConnectLateRpc")]
            pub SetPlayerDidConnectLateRpc = crate::GlobalNamespace::GameplayRpcManager_SetPlayerDidConnectLateRpc;
            #[cfg(feature = "GameplayRpcManager+SetSongStartTimeRpc")]
            pub SetSongStartTimeRpc = crate::GlobalNamespace::GameplayRpcManager_SetSongStartTimeRpc;
            #[cfg(feature = "GameplayRpcManager+SliderSpawnedRpc")]
            pub SliderSpawnedRpc = crate::GlobalNamespace::GameplayRpcManager_SliderSpawnedRpc;
        }
        methods {
            inst fn Dispose();
            inst fn GetGameplaySceneReady();
            inst fn GetGameplaySongReady();
            inst fn InvokeGetGameplayLevelReadyCallback(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeGetGameplaySceneReadyCallback(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeLevelFinishedCallback(userId: __il::Gc<__il::Il2CppString>, results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn InvokeNoteWasCutCallback(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteCutInfo: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            inst fn InvokeNoteWasMissedCallback(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteMissInfo: __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>);
            inst fn InvokeNoteWasSpawnedCallback(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteSpawnInfo: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            inst fn InvokeObstacleWasSpawnedCallback(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, obstacleSpawnInfo: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            inst fn InvokeRequestReturnToMenuCallback(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeReturnToMenuCallback(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeSetGameplaySceneReadyCallback(userId: __il::Gc<__il::Il2CppString>, playerSpecificSettingsNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn InvokeSetGameplaySceneSyncFinishCallback(userId: __il::Gc<__il::Il2CppString>, playersAtGameStart: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeSetGameplaySongReadyCallback(userId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeSetPlayerDidConnectLate(userId: __il::Gc<__il::Il2CppString>, failedUserId: __il::Gc<__il::Il2CppString>, playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn InvokeSetSongStartTimeCallback(userId: __il::Gc<__il::Il2CppString>, startTime: i64);
            inst fn InvokeSliderWasSpawnedCallback(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, sliderSpawnInfo: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            inst fn LevelFinished(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn NoteCut(songTime: f32, noteCutInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            inst fn NoteMissed(songTime: f32, noteMissInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>);
            inst fn NoteSpawned(songTime: f32, noteSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            inst fn ObstacleSpawned(songTime: f32, obstacleSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            inst fn RequestReturnToMenu();
            inst fn ReturnToMenu();
            inst fn SetGameplaySceneReady(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>);
            inst fn SetGameplaySceneSyncFinished(playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn SetGameplaySongReady();
            inst fn SetPlayerDidConnectLate(usedId: __il::Gc<__il::Il2CppString>, playersAtGameStartNetSerializable: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn SetSongStartTime(startTime: i64);
            inst fn SliderSpawned(songTime: f32, sliderSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
            inst fn add_getGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_getGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_noteWasCutEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            inst fn add_noteWasMissedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            inst fn add_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            inst fn add_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            inst fn add_requestReturnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_returnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_setGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
            inst fn add_setGameplaySceneSyncFinishedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_setGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_setPlayerDidConnectLateEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            inst fn add_setSongStartTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn add_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            inst fn get_enabled() -> bool;
            inst fn remove_getGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_getGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_noteWasCutEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            inst fn remove_noteWasMissedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            inst fn remove_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            inst fn remove_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            inst fn remove_requestReturnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_returnToMenuEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_setGameplaySceneReadyEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
            inst fn remove_setGameplaySceneSyncFinishedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_setGameplaySongReadyEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_setPlayerDidConnectLateEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>>>);
            inst fn remove_setSongStartTimeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>);
            inst fn remove_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            inst fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+GetGameplaySceneReadyRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/GetGameplaySceneReadyRpc", feature = "GameplayRpcManager+GetGameplaySceneReadyRpc")]
    class GameplayRpcManager_GetGameplaySceneReadyRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+GetGameplaySongReadyRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/GetGameplaySongReadyRpc", feature = "GameplayRpcManager+GetGameplaySongReadyRpc")]
    class GameplayRpcManager_GetGameplaySongReadyRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+LevelFinishedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/LevelFinishedRpc", feature = "GameplayRpcManager+LevelFinishedRpc")]
    class GameplayRpcManager_LevelFinishedRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+NoteCutRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/NoteCutRpc", feature = "GameplayRpcManager+NoteCutRpc")]
    class GameplayRpcManager_NoteCutRpc: crate::GlobalNamespace::RemoteProcedureCall_2<f32, __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+NoteMissedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/NoteMissedRpc", feature = "GameplayRpcManager+NoteMissedRpc")]
    class GameplayRpcManager_NoteMissedRpc: crate::GlobalNamespace::RemoteProcedureCall_2<f32, __il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+NoteSpawnedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/NoteSpawnedRpc", feature = "GameplayRpcManager+NoteSpawnedRpc")]
    class GameplayRpcManager_NoteSpawnedRpc: crate::GlobalNamespace::RemoteProcedureCall_2<f32, __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+ObstacleSpawnedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/ObstacleSpawnedRpc", feature = "GameplayRpcManager+ObstacleSpawnedRpc")]
    class GameplayRpcManager_ObstacleSpawnedRpc: crate::GlobalNamespace::RemoteProcedureCall_2<f32, __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+RequestReturnToMenuRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/RequestReturnToMenuRpc", feature = "GameplayRpcManager+RequestReturnToMenuRpc")]
    class GameplayRpcManager_RequestReturnToMenuRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+ReturnToMenuRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/ReturnToMenuRpc", feature = "GameplayRpcManager+ReturnToMenuRpc")]
    class GameplayRpcManager_ReturnToMenuRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+RpcType")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/RpcType")]
    enum GameplayRpcManager_RpcType: u8 {
        GetGameplaySceneReady = 2u8,
        GetGameplaySongReady = 5u8,
        LevelFinished = 9u8,
        NoteCut = 7u8,
        NoteMissed = 8u8,
        NoteSpawned = 12u8,
        ObstacleSpawned = 13u8,
        RequestReturnToMenu = 11u8,
        ReturnToMenu = 10u8,
        SetActivePlayerFailedToConnect = 3u8,
        SetGameplaySceneReady = 1u8,
        SetGameplaySceneSyncFinish = 0u8,
        SetGameplaySongReady = 4u8,
        SetSongStartTime = 6u8,
        SliderSpawned = 14u8,
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SetGameplaySceneReadyRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SetGameplaySceneReadyRpc", feature = "GameplayRpcManager+SetGameplaySceneReadyRpc")]
    class GameplayRpcManager_SetGameplaySceneReadyRpc: crate::GlobalNamespace::RemoteProcedureCall_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SetGameplaySceneSyncFinishedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SetGameplaySceneSyncFinishedRpc", feature = "GameplayRpcManager+SetGameplaySceneSyncFinishedRpc")]
    class GameplayRpcManager_SetGameplaySceneSyncFinishedRpc: crate::GlobalNamespace::RemoteProcedureCall_2<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SetGameplaySongReadyRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SetGameplaySongReadyRpc", feature = "GameplayRpcManager+SetGameplaySongReadyRpc")]
    class GameplayRpcManager_SetGameplaySongReadyRpc: crate::GlobalNamespace::RemoteProcedureCall {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SetPlayerDidConnectLateRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SetPlayerDidConnectLateRpc", feature = "GameplayRpcManager+SetPlayerDidConnectLateRpc")]
    class GameplayRpcManager_SetPlayerDidConnectLateRpc: crate::GlobalNamespace::RemoteProcedureCall_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsAtStartNetSerializable>, __il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SetSongStartTimeRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SetSongStartTimeRpc", feature = "GameplayRpcManager+SetSongStartTimeRpc")]
    class GameplayRpcManager_SetSongStartTimeRpc: crate::GlobalNamespace::RemoteProcedureCall_1<i64> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameplayRpcManager+SliderSpawnedRpc")]
cordl_type! {
    #[il2cpp("", "GameplayRpcManager/SliderSpawnedRpc", feature = "GameplayRpcManager+SliderSpawnedRpc")]
    class GameplayRpcManager_SliderSpawnedRpc: crate::GlobalNamespace::RemoteProcedureCall_2<f32, __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
