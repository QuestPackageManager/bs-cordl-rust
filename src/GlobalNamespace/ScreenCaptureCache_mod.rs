use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenCaptureCache")]
cordl_type! {
    #[il2cpp("", "ScreenCaptureCache", feature = "ScreenCaptureCache")]
    class ScreenCaptureCache: __il::Il2CppObject {
        fields {
            pub _cache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType, __il::Gc<crate::UnityEngine::Texture2D>>>,
        }
        types {
            #[cfg(feature = "ScreenCaptureCache+ScreenshotType")]
            pub ScreenshotType = crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType;
        }
        methods {
            inst fn GetLastScreenshot(screenshotType: crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType) -> __il::Gc<crate::UnityEngine::Texture2D>;
            ctor fn New();
            inst fn StoreScreenshot(screenshotType: crate::GlobalNamespace::ScreenCaptureCache_ScreenshotType, texture: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenCaptureCache+ScreenshotType")]
cordl_type! {
    #[il2cpp("", "ScreenCaptureCache/ScreenshotType")]
    enum ScreenCaptureCache_ScreenshotType: i32 {
        Game = 0i32,
        Menu = 1i32,
        Other = 2i32,
    }
}
