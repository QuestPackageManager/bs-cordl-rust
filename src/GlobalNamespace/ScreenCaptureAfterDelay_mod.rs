use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenCaptureAfterDelay")]
cordl_type! {
    #[il2cpp("", "ScreenCaptureAfterDelay", feature = "ScreenCaptureAfterDelay")]
    class ScreenCaptureAfterDelay: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mainEffectController: __il::Gc<crate::GlobalNamespace::MainEffectController>,
            pub _screenCaptureCache: __il::Gc<crate::GlobalNamespace::ScreenCaptureCache>,
            pub _initData: __il::Gc<crate::GlobalNamespace::ScreenCaptureAfterDelay_InitData>,
            pub _captureTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _captureRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        types {
            #[cfg(feature = "ScreenCaptureAfterDelay+InitData")]
            pub InitData = crate::GlobalNamespace::ScreenCaptureAfterDelay_InitData;
        }
        methods {
            inst fn HandleMainEffectControllerAfterImageEffectEvent(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenCaptureAfterDelay+InitData")]
cordl_type! {
    #[il2cpp("", "ScreenCaptureAfterDelay/InitData", feature = "ScreenCaptureAfterDelay+InitData")]
    class ScreenCaptureAfterDelay_InitData: __il::Il2CppObject {
        fields {
            pub screenshotType: crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType,
            pub screenCaptureTime: f32,
            pub pixelsWidth: i32,
            pub pixelsHeight: i32,
        }
        methods {
            ctor fn New(screenshotType: crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType, screenCaptureTime: f32, pixelsWidth: i32, pixelsHeight: i32);
            inst fn _ctor(screenshotType: crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType, screenCaptureTime: f32, pixelsWidth: i32, pixelsHeight: i32) = ".ctor";
        }
    }
}
