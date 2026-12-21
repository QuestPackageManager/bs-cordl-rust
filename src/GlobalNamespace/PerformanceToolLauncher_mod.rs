use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceToolLauncher")]
cordl_type! {
    #[il2cpp("", "PerformanceToolLauncher", feature = "PerformanceToolLauncher")]
    class PerformanceToolLauncher: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _assets: crate::GlobalNamespace::PerformanceToolLauncher_Assets,
        }
        types {
            #[cfg(feature = "PerformanceToolLauncher+Assets")]
            pub Assets = crate::GlobalNamespace::PerformanceToolLauncher_Assets;
            #[cfg(feature = "PerformanceToolLauncher+OverrideConfig")]
            pub OverrideConfig = crate::GlobalNamespace::PerformanceToolLauncher_OverrideConfig;
        }
        methods {
            inst fn Initialize(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>, recPlayState: __il::Gc<crate::GlobalNamespace::RecPlayBehaviour_State>, songController: __il::Gc<crate::GlobalNamespace::SongController>, timeSync: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>, gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>, objectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>, callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, overrideConfig: crate::System::Nullable_1<crate::GlobalNamespace::PerformanceToolLauncher_OverrideConfig>);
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
#[cfg(feature = "cordl_class_PerformanceToolLauncher+OverrideConfig")]
cordl_type! {
    #[il2cpp("", "PerformanceToolLauncher/OverrideConfig", feature = "PerformanceToolLauncher+OverrideConfig")]
    struct PerformanceToolLauncher_OverrideConfig {
        fields {
            pub enableAutoplay: bool,
            pub enableRecording: bool,
        }
    }
}
