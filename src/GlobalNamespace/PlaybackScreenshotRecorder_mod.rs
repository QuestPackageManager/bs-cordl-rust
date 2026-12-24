use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlaybackScreenshotRecorder")]
cordl_type! {
    #[il2cpp("", "PlaybackScreenshotRecorder", feature = "PlaybackScreenshotRecorder")]
    class PlaybackScreenshotRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _directory: __il::Gc<__il::Il2CppString>,
            pub _playbackRenderer: __il::Gc<crate::GlobalNamespace::PlaybackRenderer>,
            pub _frameNumber: i32,
        }
        methods {
            static fn ConvertRenderTexture(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn HandleTexturesReady();
            inst fn Init(directory: __il::Gc<__il::Il2CppString>, framerate: i32, playbackRenderer: __il::Gc<crate::GlobalNamespace::PlaybackRenderer>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SaveScreenshot(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>, directory: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_directory() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
