use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSystemInit")]
cordl_type! {
    #[il2cpp("", "MainSystemInit", feature = "MainSystemInit")]
    class MainSystemInit: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModelSO>,
            pub _playerDataFileManager: __il::Gc<crate::GlobalNamespace::PlayerDataFileManagerSO>,
            pub _playerDataModelPrefab: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _campaignProgressModelPrefab: __il::Gc<crate::GlobalNamespace::CampaignProgressModel>,
            pub _customLevelLoaderPrefab: __il::Gc<crate::GlobalNamespace::CustomLevelLoader>,
            pub _multiplayerSessionManagerPrefab: __il::Gc<crate::GlobalNamespace::BeatSaberMultiplayerSessionManager>,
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
            pub _leaderboardScoreUploader: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader>,
            pub _platformLeaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::CoroutineStarter>,
            pub _defaultMaxCachedBeatmapLevels: i32,
            pub _hapticFeedbackControllerPrefab: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _audioManagerConfig: __il::Gc<crate::GlobalNamespace::AudioManagerConfigSO>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            inst fn Init(settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>);
            inst fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>, destination: __il::Gc<crate::BeatSaber::Destinations::Destination>);
            inst fn InstallOculusDestinationBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn InstallPlatformLeaderboardsModel(container: __il::Gc<crate::Zenject::DiContainer>, isRunningFromTests: bool);
            inst fn InstallRichPresence(container: __il::Gc<crate::Zenject::DiContainer>, isRunningFromTests: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
