use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerModeSelectionFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "MultiplayerModeSelectionFlowCoordinator", feature = "MultiplayerModeSelectionFlowCoordinator")]
    class MultiplayerModeSelectionFlowCoordinator: crate::HMUI::FlowCoordinator, marker = UnityObject {
        fields {
            pub _ambienceAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
            pub _gameServerBrowserFlowCoordinator: __il::Gc<crate::GlobalNamespace::GameServerBrowserFlowCoordinator>,
            pub _gameServerLobbyFlowCoordinator: __il::Gc<crate::GlobalNamespace::GameServerLobbyFlowCoordinator>,
            pub _multiplayerModeSelectionViewController: __il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionViewController>,
            pub _createServerViewController: __il::Gc<crate::GlobalNamespace::CreateServerViewController>,
            pub _joinQuickPlayViewController: __il::Gc<crate::GlobalNamespace::JoinQuickPlayViewController>,
            pub _serverCodeEntryViewController: __il::Gc<crate::GlobalNamespace::ServerCodeEntryViewController>,
            pub _simpleDialogPromptViewController: __il::Gc<crate::GlobalNamespace::SimpleDialogPromptViewController>,
            pub _joiningLobbyViewController: __il::Gc<crate::GlobalNamespace::JoiningLobbyViewController>,
            pub _unifiedNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::IUnifiedNetworkPlayerModel>,
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _lobbyDataModelsManager: __il::Gc<crate::GlobalNamespace::LobbyDataModelsManager>,
            pub _multiplayerLobbyConnectionController: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyConnectionController>,
            pub _multiplayerStatusModel: __il::Gc<crate::GlobalNamespace::IMultiplayerStatusModel>,
            pub _quickPlaySetupModel: __il::Gc<crate::GlobalNamespace::IQuickPlaySetupModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateController>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionFlowCoordinator>>>,
            pub _joiningLobbyCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _modeSelectionCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _transitionFinishedTaskSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub _quickPlaySetupData: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>,
            pub _lobbyDestination: __il::Gc<crate::GlobalNamespace::SelectMultiplayerLobbyDestination>,
        }
        consts {
            kLabelJoinQuickPlayLocalizationKey: &'static str = "LABEL_JOIN_QUICK_PLAY";
            kLabelMultiplayerModeSelectionLocalizationKey: &'static str = "LABEL_MULTIPLAYER_MODE_SELECTION";
        }
        methods {
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            virtual(4) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(5) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleConnectedPlayerManagerCreated(networkPlayerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            inst fn HandleCreateServerViewControllerDidFinish(success: bool, data: crate::GlobalNamespace::CreateServerFormData);
            inst fn HandleGameServerBrowserFlowCoordinatorDidFinish(flowCoordinator: __il::Gc<crate::GlobalNamespace::GameServerBrowserFlowCoordinator>);
            inst fn HandleGameServerLobbyFlowCoordinatorDidFinish();
            inst fn HandleGameServerLobbyFlowCoordinatorWillFinish();
            inst fn HandleJoinQuickPlayViewControllerDidFinish(success: bool);
            inst fn HandleJoiningLobbyViewControllerDidCancel();
            inst fn HandleMultiplayerLobbyConnectionControllerConnectionFailed(connectionType: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType, reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn HandleMultiplayerLobbyConnectionControllerConnectionSuccess();
            inst fn HandleMultiplayerLobbyConnectionControllerConnectionSuccessActivateModel();
            inst fn HandleMultiplayerLobbyControllerDidFinish(viewController: __il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionViewController>, menuButton: crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton);
            inst fn HandleServerCodeEntryViewControllerDidFinish(success: bool, code: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn PresentConnectionErrorDialog(connectionType: crate::GlobalNamespace::MultiplayerLobbyConnectionController_LobbyConnectionType, reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn PresentMasterServerUnavailableErrorDialog(reason: crate::GlobalNamespace::MultiplayerUnavailableReason, exception: __il::Gc<crate::System::Exception>, maintenanceWindowEndTime: crate::System::Nullable_1<i64>, remoteLocalizedMessage: __il::Gc<__il::Il2CppString>);
            inst fn ProcessDeeplinkingToLobby();
            inst fn ResolveAndPresentNextFlowCoordinator(cancellationToken: crate::System::Threading::CancellationToken);
            inst fn Setup(lobbyDestination: __il::Gc<crate::GlobalNamespace::SelectMultiplayerLobbyDestination>);
            virtual(8) fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            virtual(7) fn TransitionDidFinish();
            virtual(6) fn TransitionDidStart();
            inst fn TryShowModeSelection(shouldProvideInitialViewControllers: bool, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn _HandleJoinQuickPlayViewControllerDidFinish_b__45_0() = "<HandleJoinQuickPlayViewControllerDidFinish>b__45_0";
            inst fn _PresentConnectionErrorDialog_b__53_0(btnId: i32) = "<PresentConnectionErrorDialog>b__53_0";
            inst fn _PresentConnectionErrorDialog_b__53_1(btnId: i32) = "<PresentConnectionErrorDialog>b__53_1";
            inst fn _PresentMasterServerUnavailableErrorDialog_b__54_0(btnId: i32) = "<PresentMasterServerUnavailableErrorDialog>b__54_0";
            inst fn _ResolveAndPresentNextFlowCoordinator_b__52_0() = "<ResolveAndPresentNextFlowCoordinator>b__52_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionFlowCoordinator>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionFlowCoordinator>>>);
        }
    }
}
