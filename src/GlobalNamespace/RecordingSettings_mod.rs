use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingSettings")]
cordl_type! {
    #[il2cpp("", "RecordingSettings", feature = "RecordingSettings")]
    class RecordingSettings: __il::Il2CppObject {
        fields {
            pub gameMode: __il::Gc<__il::Il2CppString>,
            pub pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub runLevel: bool,
            pub recordPerformance: bool,
            pub recordingMode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode,
            pub recordingPath: __il::Gc<__il::Il2CppString>,
            pub cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView,
            pub addDateTimeSuffixToRecordingName: bool,
            pub screenshotRecording: bool,
            pub screenshotWidth: i32,
            pub screenshotHeight: i32,
            pub framerate: i32,
            pub playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>,
            pub practice: bool,
            pub startSongTime: f32,
            pub songSpeedMultiplier: f32,
            pub overrideEnvironments: bool,
            pub environmentType: crate::System::Nullable_1<crate::GlobalNamespace::EnvironmentType>,
            pub environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub saveToOldFormat: bool,
        }
        methods {
            ctor fn New(gameMode: __il::Gc<__il::Il2CppString>, pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, runLevel: bool, recordPerformance: bool, recordingMode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode, recordingPath: __il::Gc<__il::Il2CppString>, cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView, addDateTimeSuffixToRecordingName: bool, screenshotRecording: bool, screenshotWidth: i32, screenshotHeight: i32, framerate: i32, playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>, practice: bool, startSongTime: f32, songSpeedMultiplier: f32, overrideEnvironments: bool, environmentType: crate::System::Nullable_1<crate::GlobalNamespace::EnvironmentType>, environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, saveToOldFormat: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(gameMode: __il::Gc<__il::Il2CppString>, pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, runLevel: bool, recordPerformance: bool, recordingMode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode, recordingPath: __il::Gc<__il::Il2CppString>, cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView, addDateTimeSuffixToRecordingName: bool, screenshotRecording: bool, screenshotWidth: i32, screenshotHeight: i32, framerate: i32, playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>, practice: bool, startSongTime: f32, songSpeedMultiplier: f32, overrideEnvironments: bool, environmentType: crate::System::Nullable_1<crate::GlobalNamespace::EnvironmentType>, environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, saveToOldFormat: bool) = ".ctor";
        }
    }
}
