use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectsMovementRecorder")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorder", feature = "ObjectsMovementRecorder")]
    class ObjectsMovementRecorder: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _poseObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PoseObject>>>,
            pub _livPoseObjectId: __il::Gc<crate::GlobalNamespace::PoseObjectIdSO>,
            pub _recorder: __il::Gc<crate::GlobalNamespace::PosesRecorder>,
            pub _playback: __il::Gc<crate::GlobalNamespace::PosesPlayback>,
            pub _playbackScreenshotRecorder: __il::Gc<crate::GlobalNamespace::PlaybackScreenshotRecorder>,
            pub _playbackRender: __il::Gc<crate::GlobalNamespace::PlaybackRenderer>,
            pub _externalCameraPrefab: __il::Gc<crate::UnityEngine::Camera>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _hmdCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _initData: __il::Gc<crate::GlobalNamespace::ObjectsMovementRecorder_InitData>,
            pub _mode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode,
            pub _recordingPath: __il::Gc<__il::Il2CppString>,
            pub _cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView,
            pub _externalCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>,
            pub _logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
            pub _posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>,
        }
        types {
            #[cfg(feature = "ObjectsMovementRecorder+CameraView")]
            pub CameraView = crate::GlobalNamespace::ObjectsMovementRecorder_CameraView;
            #[cfg(feature = "ObjectsMovementRecorder+InitData")]
            pub InitData = crate::GlobalNamespace::ObjectsMovementRecorder_InitData;
            #[cfg(feature = "ObjectsMovementRecorder+Mode")]
            pub Mode = crate::GlobalNamespace::ObjectsMovementRecorder_Mode;
        }
        methods {
            inst fn HandleGameStateChanged();
            inst fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ObjectsMovementRecorder+CameraView")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorder/CameraView")]
    enum ObjectsMovementRecorder_CameraView: i32 {
        FirstPerson = 0i32,
        ThirdPerson = 1i32,
    }
}
#[cfg(feature = "cordl_class_ObjectsMovementRecorder+InitData")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorder/InitData", feature = "ObjectsMovementRecorder+InitData")]
    class ObjectsMovementRecorder_InitData: __il::Il2CppObject {
        fields {
            pub mode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode,
            pub recordingPath: __il::Gc<__il::Il2CppString>,
            pub cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView,
            pub addDateTimeSuffixToRecordingName: bool,
            pub screenshotRecording: bool,
            pub screenshotWidth: i32,
            pub screenshotHeight: i32,
            pub framerate: i32,
            pub playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>,
            pub saveToOldFormat: bool,
            pub posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>,
            pub logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
        }
        methods {
            ctor fn New(mode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode, recordingPath: __il::Gc<__il::Il2CppString>, cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView, addDateTimeSuffixToRecordingName: bool, screenshotRecording: bool, screenshotWidth: i32, screenshotHeight: i32, framerate: i32, playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>, saveToOldFormat: bool, logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>, posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>);
            inst fn _ctor(mode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode, recordingPath: __il::Gc<__il::Il2CppString>, cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView, addDateTimeSuffixToRecordingName: bool, screenshotRecording: bool, screenshotWidth: i32, screenshotHeight: i32, framerate: i32, playbackScreenshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot>>>, saveToOldFormat: bool, logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>, posesSerializer: __il::Gc<crate::GlobalNamespace::IPosesSerializer>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ObjectsMovementRecorder+Mode")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorder/Mode")]
    enum ObjectsMovementRecorder_Mode: i32 {
        Off = 2i32,
        Playback = 1i32,
        Record = 0i32,
    }
}
