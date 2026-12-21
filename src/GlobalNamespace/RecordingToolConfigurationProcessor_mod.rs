use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolConfigurationProcessor")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigurationProcessor", feature = "RecordingToolConfigurationProcessor")]
    class RecordingToolConfigurationProcessor: __il::Il2CppObject {
        fields {
            pub _commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
            pub _logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
            pub _posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>,
            pub _environmentListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
        }
        consts {
            kDefaultMrcLayersMask: &'static str = "DefaultMrcLayers";
            kEverythingLayerMask: &'static str = "Everything";
            kNormalEnvironmentNameSuffix: &'static str = "Environment";
            kNormalEnvironmentType: &'static str = "Normal";
            kNothingLayerMask: &'static str = "Nothing";
            kSoloMode: &'static str = "Solo";
        }
        types {
            #[cfg(feature = "RecordingToolConfigurationProcessor+ColorSaveData")]
            pub ColorSaveData = crate::GlobalNamespace::RecordingToolConfigurationProcessor_ColorSaveData;
            #[cfg(feature = "RecordingToolConfigurationProcessor+PlaybackScreenshot")]
            pub PlaybackScreenshot = crate::GlobalNamespace::RecordingToolConfigurationProcessor_PlaybackScreenshot;
            #[cfg(feature = "RecordingToolConfigurationProcessor+RecordingConfiguration")]
            pub RecordingConfiguration = crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingConfiguration;
            #[cfg(feature = "RecordingToolConfigurationProcessor+RecordingToolConfiguration")]
            pub RecordingToolConfiguration = crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingToolConfiguration;
        }
        methods {
            inst fn CreateMenuDestinationFromConfiguration(recordingSettings: __il::Gc<crate::GlobalNamespace::RecordingSettings>, quitAppAfterRun: bool) -> __il::Gc<crate::GlobalNamespace::MenuDestination>;
            inst fn CreateObjectsMovementRecorderInitDataFromConfiguration(recordingSettings: __il::Gc<crate::GlobalNamespace::RecordingSettings>) -> __il::Gc<crate::GlobalNamespace::ObjectsMovementRecorder_InitData>;
            inst fn CreateRecordingToolSettingsFromConfiguration(recordingToolConfiguration: __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingToolConfiguration>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>) -> __il::Gc<crate::GlobalNamespace::RecordingToolSettings>;
            inst fn DeserializeConfigurationFile(jsonData: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingToolConfiguration>;
            inst fn GetConfigFilePath() -> __il::Gc<__il::Il2CppString>;
            static fn GetDefaultMrcLayersMask() -> crate::UnityEngine::LayerMask;
            inst fn GetLayerMask(layerName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::LayerMask;
            inst fn GetLayersMask(layerNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::LayerMask;
            static fn GetLevelPackAndLevelPreviewForLevelId(packId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) -> crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>;
            inst fn IsRecordingToolEnabled() -> bool;
            inst fn LoadConfiguration(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingToolConfiguration>;
            inst fn LoadConfigurationFile(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult, logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>, posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>, environmentListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>);
            inst fn _ctor(commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult, logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>, posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>, environmentListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RecordingToolConfigurationProcessor+ColorSaveData")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigurationProcessor/ColorSaveData", feature = "RecordingToolConfigurationProcessor+ColorSaveData")]
    class RecordingToolConfigurationProcessor_ColorSaveData: __il::Il2CppObject {
        fields {
            pub r: f32,
            pub g: f32,
            pub b: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RecordingToolConfigurationProcessor+PlaybackScreenshot")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigurationProcessor/PlaybackScreenshot", feature = "RecordingToolConfigurationProcessor+PlaybackScreenshot")]
    class RecordingToolConfigurationProcessor_PlaybackScreenshot: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub includedLayers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub excludedLayers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub backgroundColor: __il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_ColorSaveData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RecordingToolConfigurationProcessor+RecordingConfiguration")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigurationProcessor/RecordingConfiguration", feature = "RecordingToolConfigurationProcessor+RecordingConfiguration")]
    class RecordingToolConfigurationProcessor_RecordingConfiguration: __il::Il2CppObject {
        fields {
            pub mode: __il::Gc<__il::Il2CppString>,
            pub packID: __il::Gc<__il::Il2CppString>,
            pub levelID: __il::Gc<__il::Il2CppString>,
            pub difficulty: __il::Gc<__il::Il2CppString>,
            pub characteristic: __il::Gc<__il::Il2CppString>,
            pub runLevel: bool,
            pub recordPerformance: bool,
            pub recordingMode: __il::Gc<__il::Il2CppString>,
            pub recordingPath: __il::Gc<__il::Il2CppString>,
            pub cameraView: __il::Gc<__il::Il2CppString>,
            pub addDateTimeSuffixToRecordingName: bool,
            pub screenshotRecording: bool,
            pub screenshotWidth: i32,
            pub screenshotHeight: i32,
            pub framerate: i32,
            pub playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_PlaybackScreenshot>>>,
            pub practice: bool,
            pub startSongTime: f32,
            pub songSpeedMultiplier: f32,
            pub overrideEnvironments: bool,
            pub environmentType: __il::Gc<__il::Il2CppString>,
            pub environmentName: __il::Gc<__il::Il2CppString>,
            pub saveToOldFormat: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RecordingToolConfigurationProcessor+RecordingToolConfiguration")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigurationProcessor/RecordingToolConfiguration", feature = "RecordingToolConfigurationProcessor+RecordingToolConfiguration")]
    class RecordingToolConfigurationProcessor_RecordingToolConfiguration: __il::Il2CppObject {
        fields {
            pub recordingConfigurations: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RecordingToolConfigurationProcessor_RecordingConfiguration>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
