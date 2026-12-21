use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectsMovementRecorderSerializedMethods")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorderSerializedMethods", feature = "ObjectsMovementRecorderSerializedMethods")]
    class ObjectsMovementRecorderSerializedMethods: __il::Il2CppObject {
        consts {
            kBackgroundPlaybackScreenshotType: &'static str = "Background";
            kFirstPersonCameraView: &'static str = "FirstPerson";
            kForegroundPlaybackScreenshotType: &'static str = "Foreground";
            kOffRecordingMode: &'static str = "Off";
            kPlaybackRecordingMode: &'static str = "Playback";
            kRecordRecordingMode: &'static str = "Record";
            kThirdPersonCameraView: &'static str = "ThirdPerson";
        }
        methods {
            static fn CameraViewFromSerializedName(name: __il::Gc<__il::Il2CppString>, cameraView: __il::ByRefMut<crate::GlobalNamespace::ObjectsMovementRecorder_CameraView>) -> bool;
            static fn ModeFromSerializedName(name: __il::Gc<__il::Il2CppString>, mode: __il::ByRefMut<crate::GlobalNamespace::ObjectsMovementRecorder_Mode>) -> bool;
            static fn PlaybackScreenshotTypeFromSerializedName(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::ByRefMut<crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type>) -> bool;
            static fn SerializedName_ObjectsMovementRecorder_CameraView1(cameraView: crate::GlobalNamespace::ObjectsMovementRecorder_CameraView) -> __il::Gc<__il::Il2CppString> = "SerializedName";
            static fn SerializedName_ObjectsMovementRecorder_Mode0(mode: crate::GlobalNamespace::ObjectsMovementRecorder_Mode) -> __il::Gc<__il::Il2CppString> = "SerializedName";
            static fn SerializedName_PlaybackRenderer_PlaybackScreenshot_Type2(_cordl_type: crate::GlobalNamespace::PlaybackRenderer_PlaybackScreenshot_Type) -> __il::Gc<__il::Il2CppString> = "SerializedName";
        }
    }
}
