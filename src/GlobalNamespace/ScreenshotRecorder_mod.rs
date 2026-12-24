use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenshotRecorder")]
cordl_type! {
    #[il2cpp("", "ScreenshotRecorder", feature = "ScreenshotRecorder")]
    class ScreenshotRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _directory: __il::Gc<__il::Il2CppString>,
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _frameRate: i32,
            pub _forceFixedFramerate: bool,
            pub _interval: i32,
            pub _recordingType: crate::GlobalNamespace::ScreenshotRecorder_RecordingType,
            pub _pauseWithPButton: bool,
            pub _antiAlias: i32,
            pub _screenshotWidth: i32,
            pub _screenshotHeight: i32,
            pub _counter: i32,
            pub _originalTimeScale: f32,
            pub _paused: bool,
            pub _frameNum: i32,
            pub _cubemapLeftEye: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _cubemapRighEye: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _equirectTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _cameraRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        types {
            #[cfg(feature = "ScreenshotRecorder+RecordingType")]
            pub RecordingType = crate::GlobalNamespace::ScreenshotRecorder_RecordingType;
        }
        methods {
            inst fn ConvertRenderTexture(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SaveCameraScreenshot();
            inst fn SaveTextureScreenshot(tex: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn _ctor() = ".ctor";
            inst fn get_directory() -> __il::Gc<__il::Il2CppString>;
            inst fn set_directory(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_ScreenshotRecorder+RecordingType")]
cordl_type! {
    #[il2cpp("", "ScreenshotRecorder/RecordingType")]
    enum ScreenshotRecorder_RecordingType: i32 {
        F10ForScreenshot = 3i32,
        Interval = 4i32,
        Mono360Sequence = 2i32,
        ScreenshotOnPause = 5i32,
        Sequence = 0i32,
        Stereo360Sequence = 1i32,
    }
}
