use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerLobbyFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "GameServerLobbyFlowCoordinator", feature = "GameServerLobbyFlowCoordinator")]
    class GameServerLobbyFlowCoordinator: crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase, marker = UnityObject {
        fields {
            pub _screenMode: __il::Gc<crate::HMUI::ScreenModeSO>,
            pub _ambienceAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _serverPlayerListViewController: __il::Gc<crate::GlobalNamespace::ServerPlayerListViewController>,
            pub _selectModifiersViewController: __il::Gc<crate::GlobalNamespace::SelectModifiersViewController>,
            pub _multiplayerLevelSelectionFlowCoordinator: __il::Gc<crate::GlobalNamespace::MultiplayerLevelSelectionFlowCoordinator>,
            pub _multiplayerResultsViewController: __il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>,
            pub _simpleDialogPromptViewController: __il::Gc<crate::GlobalNamespace::SimpleDialogPromptViewController>,
            pub _connectionErrorDialogViewController: __il::Gc<crate::GlobalNamespace::ConnectionErrorDialogViewController>,
            pub _multiplayerSettingsPanelController: __il::Gc<crate::GlobalNamespace::MultiplayerSettingsPanelController>,
            pub _gameplaySetupViewController: __il::Gc<crate::GlobalNamespace::GameplaySetupViewController>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _multiplayerLobbyController: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyController>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _centerStageScreenController: __il::Gc<crate::GlobalNamespace::CenterStageScreenController>,
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _lobbyGameStateModel: __il::Gc<crate::GlobalNamespace::LobbyGameStateModel>,
            pub _lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateController>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _lobbySetupViewController: __il::Gc<crate::GlobalNamespace::LobbySetupViewController>,
            pub _unifiedNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::IUnifiedNetworkPlayerModel>,
            pub _screenModeController: __il::Gc<crate::HMUI::ScreenModeController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _platformLeaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _lastSimpleLevelSelectionFlowCoordinatorState: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>,
            pub _isAlreadyFinishing: bool,
            pub _missingEntitlementsStringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _playerIdsWithoutEntitlements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub willFinishEvent: __il::Gc<crate::System::Action>,
            pub didFinishEvent: __il::Gc<crate::System::Action>,
            pub startGameOrReadyEvent: __il::Gc<crate::System::Action>,
            pub didSetupEvent: __il::Gc<crate::System::Action>,
            pub didOpenInvitePanelEvent: __il::Gc<crate::System::Action>,
            pub _rejoinQuickPlay_k__BackingField: bool,
        }
        consts {
            kMaxPredictedStartTimeDifferenceMs: i64 = 1500i64;
            kTitleClientSetupLocalizationKey: &'static str = "TITLE_CLIENT_SETUP";
            kTitleHostSetupLocalizationKey: &'static str = "TITLE_HOST_SETUP";
            kTitleQuickPlayLobbyLocalizationKey: &'static str = "TITLE_QUICK_PLAY_LOBBY";
            kTitleSelectLevelLocalizationKey: &'static str = "TITLE_SELECT_LEVEL";
            kTitleSelectModifiersLocalizationKey: &'static str = "TITLE_SELECT_MODIFIERS";
            kTitleSuggestModifiersLocalizationKey: &'static str = "TITLE_SUGGEST_MODIFIERS";
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn DismissViewControllersAndCoordinators();
            inst fn Finish(finishedCallback: __il::Gc<crate::System::Action>, withFadeOut: bool);
            inst fn GetInitialGameState();
            virtual(21) fn GetLobbyType() -> crate::GlobalNamespace::GameServerLobbyFlowCoordinatorBase_LobbyType;
            inst fn GetLocalizedTitle() -> __il::Gc<__il::Il2CppString>;
            inst fn HandleLobbyGameBeforeSceneSwitchCallback();
            inst fn HandleLobbyGameStateControllerCancelStartTime();
            inst fn HandleLobbyGameStateControllerCountdownCancelled();
            inst fn HandleLobbyGameStateControllerCountdownStarted();
            inst fn HandleLobbyGameStateControllerGameStarted(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn HandleLobbyGameStateControllerGameStartedPresentView(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn HandleLobbyGameStateControllerGameStateChanged(state: crate::GlobalNamespace::MultiplayerLobbyState);
            inst fn HandleLobbyGameStateControllerLevelDidGetDisconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn HandleLobbyGameStateControllerLevelFinished(multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupData>, multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>);
            inst fn HandleLobbyGameStateControllerLobbyDisconnected();
            inst fn HandleLobbyGameStateControllerSongStillDownloading();
            inst fn HandleLobbyGameStateControllerStartTimeChanged();
            inst fn HandleLobbyGameStateStartButtonEnabled(cannotStartGameReason: crate::GlobalNamespace::CannotStartGameReason);
            inst fn HandleLobbyPlayerPermissionsModelPermissionsChanged();
            inst fn HandleLobbyPlayersDataModelDidChange(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleLobbySetupViewControllerCancelGameOrUnready();
            inst fn HandleLobbySetupViewControllerClearSelectedBeatmap();
            inst fn HandleLobbySetupViewControllerClearSelectedModifiers();
            inst fn HandleLobbySetupViewControllerSelectBeatmap();
            inst fn HandleLobbySetupViewControllerSelectModifiers();
            inst fn HandleLobbySetupViewControllerStartGameOrReady();
            inst fn HandleMenuRpcManagerSetPlayersMissingEntitlementsToLevel(playersMissingEntitlements: __il::Gc<crate::GlobalNamespace::PlayersMissingEntitlementsNetSerializable>);
            inst fn HandleMultiplayerLevelSelectionFlowCoordinatorCancelSelectLevel();
            inst fn HandleMultiplayerLevelSelectionFlowCoordinatorDidSelectLevel(state: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>);
            inst fn HandleMultiplayerResultsViewControllerBackToLobbyPressed(viewController: __il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>);
            inst fn HandleMultiplayerResultsViewControllerBackToMenuPressed(viewController: __il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>);
            inst fn HandleMultiplayerSettingsPanelControllerPlayerActiveStateChanged(isActive: bool);
            inst fn HandleServerPlayerListViewControllerDidOpenInvitePanel();
            inst fn HandleServerPlayerListViewControllerKickPlayer(userId: __il::Gc<__il::Il2CppString>);
            inst fn HandleServerPlayerListViewControllerSelectSuggestedBeatmap(beatmapKey: crate::GlobalNamespace::BeatmapKey);
            inst fn HandleServerPlayerListViewControllerSelectSuggestedGameplayModifiers(modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            virtual(9) fn InitialViewControllerWasPresented();
            ctor fn New();
            inst fn PresentBackButtonConfirmationDialog();
            inst fn SetLobbyPlayerDataToViews(userId: __il::Gc<__il::Il2CppString>);
            inst fn SetLocalPlayerSelectedLevel(state: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>);
            inst fn SetPlayersMissingLevelText();
            inst fn SetTitle(newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn SetupLobbyWithPermissions();
            inst fn ShowBackButton(show: bool);
            inst fn ShowDisconnectDialogAndFinish(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            inst fn ShowSideViewControllers(showSideViewControllers: bool, animationType: crate::HMUI::ViewController_AnimationType);
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            virtual(7) fn TransitionDidFinish();
            virtual(6) fn TransitionDidStart();
            inst fn UpdateLocalPlayerIsActiveState(isActive: bool);
            inst fn _PresentBackButtonConfirmationDialog_b__74_0(btnIndex: i32) = "<PresentBackButtonConfirmationDialog>b__74_0";
            inst fn _ShowDisconnectDialogAndFinish_b__111_0() = "<ShowDisconnectDialogAndFinish>b__111_0";
            inst fn _ctor() = ".ctor";
            virtual(13) fn add_didFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(19) fn add_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            virtual(17) fn add_didSetupEvent(value: __il::Gc<crate::System::Action>);
            virtual(15) fn add_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
            virtual(11) fn add_willFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isManaged() -> bool;
            inst fn get_isPartyOwner() -> bool;
            inst fn get_isPublicGame() -> bool;
            inst fn get_isQuickPlayServer() -> bool;
            inst fn get_isQuickStartServer() -> bool;
            inst fn get_rejoinQuickPlay() -> bool;
            virtual(14) fn remove_didFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(20) fn remove_didOpenInvitePanelEvent(value: __il::Gc<crate::System::Action>);
            virtual(18) fn remove_didSetupEvent(value: __il::Gc<crate::System::Action>);
            virtual(16) fn remove_startGameOrReadyEvent(value: __il::Gc<crate::System::Action>);
            virtual(12) fn remove_willFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_rejoinQuickPlay(value: bool);
        }
    }
}
