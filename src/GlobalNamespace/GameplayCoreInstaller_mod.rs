use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayCoreInstaller")]
cordl_type! {
    #[il2cpp("", "GameplayCoreInstaller", feature = "GameplayCoreInstaller")]
    class GameplayCoreInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _beatLineManagerPrefab: __il::Gc<crate::GlobalNamespace::BeatLineManager>,
            pub _songTimeTweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _playerHeightDetectorPrefab: __il::Gc<crate::GlobalNamespace::PlayerHeightDetector>,
            pub _noteCutScoreSpawnerPrefab: __il::Gc<crate::GlobalNamespace::NoteCutScoreSpawner>,
            pub _badNoteCutEffectSpawnerPrefab: __il::Gc<crate::GlobalNamespace::BadNoteCutEffectSpawner>,
            pub _missedNoteEffectSpawnerPrefab: __il::Gc<crate::GlobalNamespace::MissedNoteEffectSpawner>,
            pub _effectPoolsManualInstaller: __il::Gc<crate::GlobalNamespace::EffectPoolsManualInstaller>,
            pub _arcAndObstacleHapticManagerEffectPrefab: __il::Gc<crate::GlobalNamespace::ArcAndObstacleHapticEffectManager>,
            pub _songProfilingControllerPrefab: __il::Gc<crate::GlobalNamespace::SongProfilingController>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _perceivedLoudnessPerLevelModel: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessPerLevelModel>,
            pub _commandLineArguments: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _gameplayAdditionalInformationSetupData: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>,
            pub _performanceToolConfig: crate::System::Nullable_1<crate::BeatSaber::Automation::PerformanceToolLauncherOverrideConfig>,
            pub _featureFlagService: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
