use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlayersManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlayersManager", feature = "MultiplayerPlayersManager")]
    class MultiplayerPlayersManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher,
        }
        fields {
            pub _activeLocalPlayerControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade>,
            pub _activeLocalPlayerDuelControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade>,
            pub _inactiveLocalPlayerControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade>,
            pub _connectedPlayerControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>,
            pub _connectedPlayerDuelControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _beatmapObjectSpawnCenter: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _playerSpawningFinished_k__BackingField: bool,
            pub playerSpawningDidFinishEvent: __il::Gc<crate::System::Action>,
            pub didSwitchPlayerToInactiveEvent: __il::Gc<crate::System::Action>,
            pub playerDidFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub playerNetworkDidFailedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>,
            pub _activeLocalPlayerFacade: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade>,
            pub _inactiveLocalPlayerFacade: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade>,
            pub _currentEventsPublisher: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher>,
            pub _currentStartSeekSongControllerProvider: __il::Gc<crate::GlobalNamespace::IStartSeekSongControllerProvider>,
            pub _activeLocalPlayerFactory: __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade_Factory>,
            pub _inactiveLocalPlayerFactory: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade_Factory>,
            pub _connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade_Factory>,
            pub _connectedPlayerControllersMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>>>,
            pub _connectedPlayerCenterFacingRotationsMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, f32>>,
            pub _allActiveAtGameStartPlayers: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
        }
        methods {
            inst fn BindPlayerFactories(layout: crate::GlobalNamespace::MultiplayerPlayerLayout);
            inst fn HandlePlayerDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn HandlePlayerNetworkDidFailed(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            ctor fn New();
            inst fn ReportLocalPlayerNetworkDidFailed(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn SpawnPlayers(localPlayerStartState: crate::GlobalNamespace::MultiplayerPlayerStartState, allActiveAtGameStartPlayers: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn SwitchLocalPlayerToInactive();
            inst fn SwitchLocalPlayerToInactiveCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn TryGetConnectedCenterFacingRotation(userId: __il::Gc<__il::Il2CppString>, centerFacingRotation: __il::ByRefMut<f32>) -> bool;
            inst fn TryGetConnectedPlayerController(userId: __il::Gc<__il::Il2CppString>, connectedPlayerController: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_didSwitchPlayerToInactiveEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn add_playerSpawningDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_activeLocalPlayerFacade() -> __il::Gc<crate::GlobalNamespace::MultiplayerLocalActivePlayerFacade>;
            inst fn get_allActiveAtGameStartPlayers() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            inst fn get_inactivePlayerFacade() -> __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerFacade>;
            inst fn get_localPlayerStartSeekSongController() -> __il::Gc<crate::GlobalNamespace::IStartSeekSongControllerProvider>;
            inst fn get_localPlayerTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_playerSpawningFinished() -> bool;
            inst fn remove_didSwitchPlayerToInactiveEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            inst fn remove_playerSpawningDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_playerSpawningFinished(value: bool);
        }
    }
}
