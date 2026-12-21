use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RichPresenceManager")]
cordl_type! {
    #[il2cpp("", "RichPresenceManager", feature = "RichPresenceManager")]
    class RichPresenceManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _tutorialScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>,
            pub _menuScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MenuScenesTransitionSetupDataSO>,
            pub _richPresencePlatformHandler: __il::Gc<crate::GlobalNamespace::IRichPresencePlatformHandler>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _lobbyGameStateModel: __il::Gc<crate::GlobalNamespace::LobbyGameStateModel>,
            pub _unifiedNetworkPlayerModel: __il::Gc<crate::GlobalNamespace::IUnifiedNetworkPlayerModel>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _menuWasLoaded: bool,
            pub _isInMultiplayerLobby: bool,
            pub _browsingMenusRichPresenceData: __il::Gc<crate::GlobalNamespace::BrowsingMenusRichPresenceData>,
            pub _inMultiplayerRichPresenceData: __il::Gc<crate::GlobalNamespace::InMultiplayerRichPresenceData>,
            pub _playingCampaignRichPresenceData: __il::Gc<crate::GlobalNamespace::PlayingCampaignRichPresenceData>,
            pub _playingTutorialPresenceData: __il::Gc<crate::GlobalNamespace::PlayingTutorialPresenceData>,
            pub _currentPresenceData: __il::Gc<crate::GlobalNamespace::IRichPresenceData>,
        }
        methods {
            inst fn Awake();
            inst fn Clear();
            inst fn HandleGameScenesManagerTransitionDidFinish(sceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, diContainer: __il::Gc<crate::Zenject::DiContainer>);
            inst fn HandleLobbyGameStateModelDidChange(newGameState: crate::GlobalNamespace::MultiplayerGameState);
            inst fn HandleLobbyPlayerPermissionChanged();
            inst fn HandleMultiplayerPartySizeChanged(currentPartySize: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetMenuPresence();
            inst fn SetPresence(presenceData: __il::Gc<crate::GlobalNamespace::IRichPresenceData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
