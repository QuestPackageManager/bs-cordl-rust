use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceToolLauncher")]
cordl_type! {
    #[il2cpp("", "PerformanceToolLauncher", feature = "PerformanceToolLauncher")]
    class PerformanceToolLauncher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _assets: crate::GlobalNamespace::PerformanceToolLauncher_Assets,
        }
        types {
            #[cfg(feature = "PerformanceToolLauncher+Assets")]
            pub Assets = crate::GlobalNamespace::PerformanceToolLauncher_Assets;
        }
        methods {
            inst fn Initialize(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>, songController: __il::Gc<crate::GlobalNamespace::SongController>, timeSync: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>, gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>, additionalInformationSetupData: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>, objectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>, callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, overrideConfig: crate::System::Nullable_1<crate::BeatSaber::Automation::PerformanceToolLauncherOverrideConfig>);
            ctor fn New();
            static fn Run(recorder: __il::Gc<crate::GlobalNamespace::PerformanceRecorder>, songController: __il::Gc<crate::GlobalNamespace::SongController>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceToolLauncher+Assets")]
cordl_type! {
    #[il2cpp("", "PerformanceToolLauncher/Assets", feature = "PerformanceToolLauncher+Assets")]
    struct PerformanceToolLauncher_Assets {
        fields {
            pub visualizer: __il::Gc<crate::GlobalNamespace::PerformanceVisualizer>,
            pub recorder: __il::Gc<crate::GlobalNamespace::PerformanceRecorder>,
        }
    }
}
