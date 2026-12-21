use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyGameStateController")]
cordl_type! {
    #[il2cpp("", "LobbyGameStateController", feature = "LobbyGameStateController")]
    class LobbyGameStateController: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILobbyGameStateController,
            crate::GlobalNamespace::ILobbyGameStateControllerBase,
            crate::System::IDisposable,
        }
        fields {
            pub _lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _multiplayerLevelLoader: __il::Gc<crate::GlobalNamespace::MultiplayerLevelLoader>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _lobbyGameStateModel: __il::Gc<crate::GlobalNamespace::LobbyGameStateModel>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub selectedLevelGameplaySetupDataChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>,
            pub gameStartedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>,
            pub gameStartCancelledEvent: __il::Gc<crate::System::Action>,
            pub countdownStartedEvent: __il::Gc<crate::System::Action>,
            pub countdownCancelledEvent: __il::Gc<crate::System::Action>,
            pub songStillDownloadingEvent: __il::Gc<crate::System::Action>,
            pub startTimeChangedEvent: __il::Gc<crate::System::Action>,
            pub levelFinishedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>,
            pub levelDidGetDisconnectedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>,
            pub lobbyDisconnectedEvent: __il::Gc<crate::System::Action>,
            pub beforeSceneSwitchCallbackEvent: __il::Gc<crate::System::Action>,
            pub lobbyStateChangedEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerLobbyState>>,
            pub startButtonEnabledEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::CannotStartGameReason>>,
            pub playerMissingEntitlementsChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>,
            pub _levelStartInitiated_k__BackingField: bool,
            pub _countdownStarted_k__BackingField: bool,
            pub _countdownEndTime_k__BackingField: i64,
            pub _isDisconnected_k__BackingField: bool,
            pub _disconnectedReason_k__BackingField: crate::GlobalNamespace::DisconnectedReason,
            pub _predictedStartTime: i64,
            pub _startTime: i64,
            pub _levelStartedOnTime: bool,
            pub _state: crate::GlobalNamespace::MultiplayerLobbyState,
            pub _cannotStartGameReason: crate::GlobalNamespace::CannotStartGameReason,
            pub _selectedLevelGameplaySetupData: __il::Gc<crate::GlobalNamespace::LevelGameplaySetupData>,
        }
        consts {
            kLongTimerMs: i64 = 60000i64;
            kShortTimerMs: i64 = 5000i64;
        }
        methods {
            inst fn Activate();
            inst fn ClearDisconnectedState();
            inst fn Deactivate();
            inst fn Dispose();
            inst fn GetCurrentLevelIfGameStarted();
            inst fn GetGameStateAndConfigurationAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn HandleMenuRpcManagerCancelCountdown(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerCancelledLevelStart(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerClearSelectedBeatmap(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerClearSelectedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleMenuRpcManagerSetCountdownEndTime(userId: __il::Gc<__il::Il2CppString>, countdownTime: i64);
            inst fn HandleMenuRpcManagerSetPlayersMissingEntitlementsToLevel(userId: __il::Gc<__il::Il2CppString>, playersMissingEntitlements: __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>);
            inst fn HandleMenuRpcManagerSetSelectedBeatmap(userId: __il::Gc<__il::Il2CppString>, beatmapKeySerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>);
            inst fn HandleMenuRpcManagerSetSelectedGameplayModifiers(userId: __il::Gc<__il::Il2CppString>, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn HandleMenuRpcManagerSetStartGameTime(userId: __il::Gc<__il::Il2CppString>, startTime: i64);
            inst fn HandleMenuRpcManagerStartedLevel(userId: __il::Gc<__il::Il2CppString>, beatmapKeyNetSerializable: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, startTime: i64);
            inst fn HandleMultiplayerLevelDidDisconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleMultiplayerLevelDidFinish(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleMultiplayerLevelLoaderCountdownFinished(gameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
            inst fn HandleMultiplayerLevelLoaderStillDownloadingSong();
            inst fn HandleMultiplayerSessionManagerConnectionOwnerStateChanged(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleMultiplayerSessionManagerDisconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleSetIsStartButtonEnabled(userId: __il::Gc<__il::Il2CppString>, cannotStartGameReason: crate::GlobalNamespace::CannotStartGameReason);
            inst fn HandleStartTimeChanged();
            inst fn IsCloseToStartGame() -> bool;
            ctor fn New();
            inst fn PredictCountdownEndTime();
            inst fn StartListeningToGameStart();
            inst fn StartMultiplayerLevel(gameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beforeSceneSwitchCallback: __il::Gc<crate::System::Action>);
            inst fn StopListeningToGameStart();
            inst fn StopLoading();
            inst fn _ctor() = ".ctor";
            inst fn add_beforeSceneSwitchCallbackEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_countdownCancelledEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_countdownStartedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_gameStartCancelledEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_gameStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            inst fn add_levelDidGetDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn add_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            inst fn add_lobbyDisconnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_lobbyStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerLobbyState>>);
            inst fn add_playerMissingEntitlementsChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            inst fn add_selectedLevelGameplaySetupDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            inst fn add_songStillDownloadingEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_startButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::CannotStartGameReason>>);
            inst fn add_startTimeChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_cannotStartGameReason() -> crate::GlobalNamespace::CannotStartGameReason;
            inst fn get_countdownEndTime() -> i64;
            inst fn get_countdownStarted() -> bool;
            inst fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            inst fn get_isDisconnected() -> bool;
            inst fn get_levelStartInitiated() -> bool;
            inst fn get_predictedCountdownEndTime() -> i64;
            inst fn get_selectedLevelGameplaySetupData() -> __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>;
            inst fn get_startTime() -> i64;
            inst fn get_state() -> crate::GlobalNamespace::MultiplayerLobbyState;
            inst fn remove_beforeSceneSwitchCallbackEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_countdownCancelledEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_countdownStartedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_gameStartCancelledEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_gameStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            inst fn remove_levelDidGetDisconnectedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::DisconnectedReason>>);
            inst fn remove_levelFinishedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>>>);
            inst fn remove_lobbyDisconnectedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_lobbyStateChangedEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerLobbyState>>);
            inst fn remove_playerMissingEntitlementsChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>>>);
            inst fn remove_selectedLevelGameplaySetupDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>>>);
            inst fn remove_songStillDownloadingEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_startButtonEnabledEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::CannotStartGameReason>>);
            inst fn remove_startTimeChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_countdownEndTime(value: i64);
            inst fn set_countdownStarted(value: bool);
            inst fn set_disconnectedReason(value: crate::GlobalNamespace::DisconnectedReason);
            inst fn set_isDisconnected(value: bool);
            inst fn set_levelStartInitiated(value: bool);
            inst fn set_startTime(value: i64);
            inst fn set_state(value: crate::GlobalNamespace::MultiplayerLobbyState);
        }
    }
}
