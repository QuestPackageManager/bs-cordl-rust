use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSystemInit")]
cordl_type! {
    #[il2cpp("", "MainSystemInit", feature = "MainSystemInit")]
    class MainSystemInit: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModelSO>,
            pub _playerDataFileManager: __il::Gc<crate::GlobalNamespace::PlayerDataFileManagerSO>,
            pub _standardLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _missionLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>,
            pub _multiplayerLevelScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelScenesTransitionSetupDataSO>,
            pub _playerDataModelPrefab: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _campaignProgressModelPrefab: __il::Gc<crate::GlobalNamespace::CampaignProgressModel>,
            pub _customLevelLoaderPrefab: __il::Gc<crate::GlobalNamespace::CustomLevelLoader>,
            pub _multiplayerSessionManagerPrefab: __il::Gc<crate::GlobalNamespace::BeatSaberMultiplayerSessionManager>,
            pub _voipManagerPrefab: __il::Gc<crate::GlobalNamespace::VoipManager>,
            pub _gameLiftNetworkPlayerModelPrefab: __il::Gc<crate::GlobalNamespace::GameLiftNetworkPlayerModel>,
            pub _localServerNetworkPlayerModelPrefab: __il::Gc<crate::GlobalNamespace::LocalServerNetworkPlayerModel>,
            pub _networkPlayerEntitlementCheckerPrefab: __il::Gc<crate::GlobalNamespace::NetworkPlayerEntitlementChecker>,
            pub _tweeningManagerPrefab: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _lightsUpdateSystemPrefab: __il::Gc<crate::GlobalNamespace::BloomPrePassLightsUpdateSystem>,
            pub _environmentAudioEffectsPlayerPrefab: __il::Gc<crate::GlobalNamespace::EnvironmentAudioEffectsPlayer>,
            pub _nodePoseSyncStateManagerPrefab: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateManager>,
            pub _unityXRHelperPrefab: __il::Gc<crate::GlobalNamespace::UnityXRHelper>,
            pub _devicelessVRHelperPrefab: __il::Gc<crate::GlobalNamespace::DevicelessVRHelper>,
            pub _richPresenceManagerPrefab: __il::Gc<crate::GlobalNamespace::RichPresenceManager>,
            pub _dlcPromoPanelData: __il::Gc<crate::GlobalNamespace::DlcPromoPanelDataSO>,
            pub _beatmapLevelsPromoData: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
            pub _steamNetworkPlayerModelPrefab: __il::Gc<crate::GlobalNamespace::SteamNetworkPlayerModel>,
            pub _oculusNetworkPlayerModelPrefab: __il::Gc<crate::GlobalNamespace::OculusNetworkPlayerModel>,
            pub _leaderboardScoreUploader: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader>,
            pub _platformLeaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::CoroutineStarter>,
            pub _menuTransitionHelperPrefab: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _defaultMaxCachedBeatmapLevels: i32,
            pub _persistentAudioNoisePrefab: __il::Gc<crate::GlobalNamespace::PersistentAudioNoiseController>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            inst fn Init(settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>);
            inst fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>, isRunningFromTests: bool);
            inst fn InstallOculusDestinationBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn InstallPlatformLeaderboardsModel(container: __il::Gc<crate::Zenject::DiContainer>, isRunningFromTests: bool);
            inst fn InstallRichPresence(container: __il::Gc<crate::Zenject::DiContainer>, isRunningFromTests: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
