use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerController")]
cordl_type! {
    #[il2cpp("", "MultiplayerController", feature = "MultiplayerController")]
    class MultiplayerController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _loadingEnvironment: __il::Gc<crate::UnityEngine::GameObject>,
            pub _multiplayerLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _playersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _sceneStartSyncController: __il::Gc<crate::GlobalNamespace::SceneStartSyncController>,
            pub _songStartSyncController: __il::Gc<crate::GlobalNamespace::SongStartSyncController>,
            pub _multiplayerLevelFinishedController: __il::Gc<crate::GlobalNamespace::MultiplayerLevelFinishedController>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _introAnimationController: __il::Gc<crate::GlobalNamespace::MultiplayerIntroAnimationController>,
            pub _outroAnimationController: __il::Gc<crate::GlobalNamespace::MultiplayerOutroAnimationController>,
            pub _menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _diContainer: __il::Gc<crate::Zenject::DiContainer>,
            pub _badgesProvider: __il::Gc<crate::GlobalNamespace::MultiplayerBadgesProvider>,
            pub stateChangedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerController_State>>,
            pub _startTime: f32,
            pub _localPlayerSyncStartState: crate::GlobalNamespace::MultiplayerPlayerStartState,
            pub _state: crate::GlobalNamespace::MultiplayerController_State,
            pub _sessionGameId: __il::Gc<__il::Il2CppString>,
            pub _resultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>,
            pub _playersSpecificSettingsAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
            pub _timeoutGetGameStateCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        consts {
            kDisconnectWaitForInitTimeSeconds: f32 = 0.5f32;
            kGetMultiplayerGameStateTimeoutSeconds: f32 = 20f32;
            kMinAnimationDurationPercentage: f32 = 0.75f32;
            kSongTimeToSongStartSyncTimeOffsetMs: i64 = -600i64;
        }
        types {
            #[cfg(feature = "MultiplayerController+State")]
            pub State = crate::GlobalNamespace::MultiplayerController_State;
        }
        methods {
            inst fn ChangeState(newState: crate::GlobalNamespace::MultiplayerController_State);
            inst fn CreateAndBindPlayersSpecificSettingsAtGameStartModel();
            inst fn EndGameplay(localPlayerResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, otherPlayerResults: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn GetCurrentSongTime(songStartSyncTime: i64) -> f32;
            inst fn GetSongStartSyncTime(introAnimationStartSyncTime: i64) -> i64;
            inst fn HandleAllResultsCollected(localPlayerResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>, otherPlayerResults: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn HandleDidSwitchPlayerToInactive();
            inst fn HandleDisconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleInitialGetGameStateFailed();
            inst fn HandleIsDisconnectedDuringLoading();
            inst fn HandleOutroAnimationDidFinish();
            inst fn HandleRpcReturnToMenu(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSceneStartSyncControllerSyncStartDidFail();
            inst fn HandleSceneStartSyncControllerSyncStartDidReceiveTooLate(sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSceneStartSyncControllerSyncStartDidSuccess(sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSetMultiplayerGameState(userId: __il::Gc<__il::Il2CppString>, gameState: crate::GlobalNamespace::MultiplayerGameState);
            inst fn HandleSongStartSyncControllerSyncResume(introAnimationStartSyncTime: i64);
            inst fn HandleSongStartSyncControllerSyncStartFailed();
            inst fn HandleSongStartSyncControllerSyncStartSuccess(introAnimationStartSyncTime: i64);
            ctor fn New();
            inst fn OnDestroy();
            inst fn PerformSongStartSync(localPlayerSyncState: crate::GlobalNamespace::MultiplayerPlayerStartState) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Start();
            inst fn StartGameplay(introAnimationStartSyncTime: i64);
            inst fn StartSceneLoadSync();
            inst fn _ctor() = ".ctor";
            inst fn add_stateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerController_State>>);
            inst fn get_state() -> crate::GlobalNamespace::MultiplayerController_State;
            inst fn remove_stateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerController_State>>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerController+State")]
cordl_type! {
    #[il2cpp("", "MultiplayerController/State")]
    enum MultiplayerController_State: i32 {
        CheckingLobbyState = 0i32,
        Finished = 6i32,
        Gameplay = 4i32,
        Intro = 3i32,
        Outro = 5i32,
        SongStartSync = 2i32,
        WaitingForPlayers = 1i32,
    }
}
