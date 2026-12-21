use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenshotLevelStarter")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter", feature = "ScreenshotLevelStarter")]
    class ScreenshotLevelStarter: __il::Il2CppObject {
        fields {
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _beatmapLevels: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _gameVersionProvider: __il::Gc<crate::BeatSaber::Init::GameVersionProvider>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _renderingParamsApplicator: __il::Gc<crate::GlobalNamespace::IRenderingParamsApplicator>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _commandQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command>>,
            pub _screenshotQueueCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _isPopPending: bool,
            pub _originalFixedDeltaTime: f32,
            pub _captureStateApplied: bool,
            pub _screenshotTexture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        consts {
            kCameraFieldOfView: f32 = 70f32;
            kCancelledGettingLevelDataVersion: &'static str = "ScreenshotLevelStarter: Getting level data version was cancelled.";
            kFmtErrorGettingLevelDataVerison: &'static str = "ScreenshotLevelStarter: Failed getting level data version: {0}";
            kFmtMessageDownloadFolder: &'static str = "ScreenshotLevelStarter: Screenshots for level found under: {0}";
            kFmtMessageErrorCharacteristicNotFound: &'static str = "ScreenshotLevelStarter: Level {0} does not have characteristic {1}";
            kFmtMessageErrorDifficultyNotFound: &'static str = "ScreenshotLevelStarter: Level {0} with characteristic {1} does not have difficulty {2}";
            kFmtMessageErrorMapNotFound: &'static str = "ScreenshotLevelStarter: Could not find beatmap level {0}";
            kFmtMessageErrorParsingDifficulty: &'static str = "ScreenshotLevelStarter: Unknown difficulty {0}, falling back to ExpertPlus";
            kFmtMessageErrorSavingMetadata: &'static str = "ScreenshotLevelStarter: Error while saving metadata to file {0}: {1}";
            kFmtMessageErrorSavingScreenshot: &'static str = "ScreenshotLevelStarter: Error while saving screenshot to path {0}: {1}";
            kFmtMessagePlayerSensitivity: &'static str = "ScreenshotLevelStarter: Level content rating {0} is hidden by the current sensitivity flag {1}";
            kFmtMessageSavingMetadata: &'static str = "ScreenshotLevelStarter: Writing metadata to path {0}";
            kFmtMessageScreenshotTaken: &'static str = "ScreenshotLevelStarter: Writing screenshot to path {0}";
            kFmtMessageScreenshottingFinished: &'static str = "ScreenshotLevelStarter: Finished screenshots for level {0}";
            kFmtMessageScreenshottingStarted: &'static str = "ScreenshotLevelStarter: Starting screenshot test for level {0}, will be stored in {1}";
            kFmtMessageSongStarted: &'static str = "ScreenshotLevelStarter: Starting screenshotting of {0}";
            kFmtMessageSongsRemaining: &'static str = "ScreenshotLevelStarter: -- There are {0} songs in queue...";
            kFmtMessaggeWontPlayError: &'static str = "ScreenshotLevelStarter: Failed launching screenshotting for {0} without retrying!";
            kFullHDHeight: i32 = 1080i32;
            kFullHDWidth: i32 = 1920i32;
            kLogPrefix: &'static str = "ScreenshotLevelStarter: ";
            kMessageDefaultingToFrameRate: &'static str = "ScreenshotLevelStarter: Defaulting to frame rate of 30 FPS, no valid command.framerate set.";
            kMessageQueueFinished: &'static str = "ScreenshotLevelStarter: ---Finished the screenshot level queue---";
            kMessageQueueStarted: &'static str = "ScreenshotLevelStarter: ---Starting the screenshot level queue---";
            kMessageSongFinished: &'static str = "ScreenshotLevelStarter: -- Finished song";
            kMessageSongStarted: &'static str = "ScreenshotLevelStarter: -- Started song";
        }
        types {
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData")]
            pub RunScreenshotLevelData = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData;
        }
        methods {
            inst fn DestroyScreenshotTexture();
            inst fn EnqueueScreenshotLevel_Il2CppString_Il2CppString_Il2CppString_f32_List_1_i32_0(levelID: __il::Gc<__il::Il2CppString>, characteristic: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, screenshotPeriod: f32, screenshotTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>, captureFramerate: i32) = "EnqueueScreenshotLevel";
            inst fn EnqueueScreenshotLevel_ScreenshotLevelStarter_RunScreenshotLevelData_Command1(command: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command) = "EnqueueScreenshotLevel";
            inst fn HandlePauseControllerCanPause(canPause: __il::Gc<crate::System::Action_1<bool>>);
            ctor fn New();
            inst fn PopWhenTransitionSettles() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn RestoreCaptureState();
            inst fn RunScreenshotLevel(command: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn RunScreenshotLevelQueue() -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn SaveBuildSpecificMetadata(metadataFolderPath: __il::Gc<__il::Il2CppString>, gameVersion: __il::ByRef<__il::Gc<__il::Il2CppString>>);
            static fn SaveDeviceMetadata(metadataFolderPath: __il::Gc<__il::Il2CppString>);
            static fn SaveMetadata(command: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command, metadataFolderPath: __il::Gc<__il::Il2CppString>, settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, playerSpecificSettings: __il::ByRef<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>>, gameplayModifiers: __il::ByRef<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>);
            static fn SaveMetadataObject(obj: __il::Gc<__il::Il2CppObject>, path: __il::Gc<__il::Il2CppString>);
            inst fn StartPopWhenTransitionSettles();
            inst fn StopScreenshotting();
            static fn TakeScreenshotFromCamera(camera: __il::Gc<crate::UnityEngine::Camera>, screenshotTexture: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn _ctor() = ".ctor";
            inst fn get_isScreenshotting() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData", feature = "ScreenshotLevelStarter+RunScreenshotLevelData")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData {
        fields {
            pub globalScreenshotSettings: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Settings,
            pub screenshotLevels: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command>>,
        }
        types {
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+BuildSpecificMetadata")]
            pub BuildSpecificMetadata = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_BuildSpecificMetadata;
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+Command")]
            pub Command = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command;
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+DeviceMetadata")]
            pub DeviceMetadata = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_DeviceMetadata;
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+FolderMetadata")]
            pub FolderMetadata = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_FolderMetadata;
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+SerializedBeatmapKey")]
            pub SerializedBeatmapKey = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_SerializedBeatmapKey;
            #[cfg(feature = "ScreenshotLevelStarter+RunScreenshotLevelData+Settings")]
            pub Settings = crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Settings;
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+BuildSpecificMetadata")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/BuildSpecificMetadata", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+BuildSpecificMetadata")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_BuildSpecificMetadata {
        fields {
            pub gameVersion: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+Command")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/Command", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+Command")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_Command {
        fields {
            pub beatmapKey: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_SerializedBeatmapKey,
            pub screenshotTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub overrideGlobalSettings: bool,
            pub settings: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Settings,
            pub differenceThreshold: f32,
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+DeviceMetadata")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/DeviceMetadata", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+DeviceMetadata")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_DeviceMetadata {
        fields {
            pub deviceUID: __il::Gc<__il::Il2CppString>,
            pub deviceName: __il::Gc<__il::Il2CppString>,
            pub deviceType: __il::Gc<__il::Il2CppString>,
            pub devicePlatform: __il::Gc<__il::Il2CppString>,
            pub deviceModel: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+FolderMetadata")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/FolderMetadata", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+FolderMetadata")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_FolderMetadata {
        fields {
            pub command: crate::GlobalNamespace::ScreenshotLevelStarter_RunScreenshotLevelData_Command,
            pub gameSettings: crate::BeatSaber::Settings::Settings,
            pub playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+SerializedBeatmapKey")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/SerializedBeatmapKey", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+SerializedBeatmapKey")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_SerializedBeatmapKey {
        fields {
            pub levelId: __il::Gc<__il::Il2CppString>,
            pub characteristic: __il::Gc<__il::Il2CppString>,
            pub difficulty: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn ToBeatmapKey(beatmapLevels: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) -> crate::GlobalNamespace::BeatmapKey;
            inst fn _ctor(levelId: __il::Gc<__il::Il2CppString>, characteristic: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotLevelStarter+RunScreenshotLevelData+Settings")]
cordl_type! {
    #[il2cpp("", "ScreenshotLevelStarter/RunScreenshotLevelData/Settings", feature = "ScreenshotLevelStarter+RunScreenshotLevelData+Settings")]
    struct ScreenshotLevelStarter_RunScreenshotLevelData_Settings {
        fields {
            pub framerate: i32,
            pub screenshotPeriod: f32,
            pub overwriteExistingFolder: bool,
        }
    }
}
