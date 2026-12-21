use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditor3D+BeatmapEditorStandardLevelScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("BeatmapEditor3D", "BeatmapEditorStandardLevelScenesTransitionSetupData", feature = "BeatmapEditor3D+BeatmapEditorStandardLevelScenesTransitionSetupData")]
    class BeatmapEditorStandardLevelScenesTransitionSetupData: crate::GlobalNamespace::LevelScenesTransitionSetupData {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
        }
        methods {
            inst fn Finish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn Init(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, data: __il::ByRef<crate::GlobalNamespace::BeatmapEditorStartTestLevelData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::BeatmapEditor3D::BeatmapEditorStandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>);
        }
    }
}
