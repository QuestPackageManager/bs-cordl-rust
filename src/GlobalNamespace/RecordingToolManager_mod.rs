use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolManager")]
cordl_type! {
    #[il2cpp("", "RecordingToolManager", feature = "RecordingToolManager")]
    class RecordingToolManager: __il::Il2CppObject {
        fields {
            pub recordingToolEnabled: bool,
            pub performanceRecordingEnabled: bool,
            pub configJsonData: __il::Gc<__il::Il2CppString>,
            pub recordingToolSettings: __il::Gc<crate::GlobalNamespace::RecordingToolSettings>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _configurationProcessor: __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _currentRecordingIndex: i32,
        }
        consts {
            kRecordingToolId: &'static str = "RecordingTool";
        }
        types {
            #[cfg(feature = "RecordingToolManager+SetupData")]
            pub SetupData = crate::GlobalNamespace::RecordingToolManager_SetupData;
        }
        methods {
            ctor fn New(processor: __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, diContainer: __il::Gc<crate::Zenject::DiContainer>, menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>);
            inst fn Run();
            inst fn SetupNextSettings() -> __il::Gc<crate::GlobalNamespace::RecordingSettings>;
            inst fn _Run_b__15_0(StandardLevelScenesTransitionSetupDataSO: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, LevelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>) = "<Run>b__15_0";
            inst fn _ctor(processor: __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, diContainer: __il::Gc<crate::Zenject::DiContainer>, menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>) = ".ctor";
            inst fn get_showRecordingToolScene() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_RecordingToolManager+SetupData")]
cordl_type! {
    #[il2cpp("", "RecordingToolManager/SetupData", feature = "RecordingToolManager+SetupData")]
    struct RecordingToolManager_SetupData {
        fields {
            pub profileSong: bool,
            pub runAutopilot: bool,
        }
    }
}
