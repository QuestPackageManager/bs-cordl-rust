use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Screen")]
cordl_type! {
    #[il2cpp("UnityEngine", "Screen", feature = "UnityEngine+Screen")]
    class Screen: __il::Il2CppObject {
        methods {
            static fn GetMSAASamples() -> i32;
            static fn GetScreenOrientation() -> crate::UnityEngine::ScreenOrientation;
            static fn SetMSAASamples(numSamples: i32);
            static fn SetResolution_FullScreenMode_RefreshRate0(width: i32, height: i32, fullscreenMode: crate::UnityEngine::FullScreenMode, preferredRefreshRate: crate::UnityEngine::RefreshRate) = "SetResolution";
            static fn SetResolution_Injected(width: i32, height: i32, fullscreenMode: crate::UnityEngine::FullScreenMode, preferredRefreshRate: __il::ByRef<crate::UnityEngine::RefreshRate>);
            static fn SetResolution__cordl_bool2(width: i32, height: i32, fullscreen: bool) = "SetResolution";
            static fn SetResolution__cordl_bool_i32_1(width: i32, height: i32, fullscreen: bool, preferredRefreshRate: i32) = "SetResolution";
            static fn get_currentResolution() -> crate::UnityEngine::Resolution;
            static fn get_currentResolution_Injected(ret: __il::ByRefMut<crate::UnityEngine::Resolution>);
            static fn get_dpi() -> f32;
            static fn get_fullScreen() -> bool;
            static fn get_height() -> i32;
            static fn get_msaaSamples() -> i32;
            static fn get_orientation() -> crate::UnityEngine::ScreenOrientation;
            static fn get_resolutions() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Resolution>>;
            static fn get_resolutions_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn get_safeArea() -> crate::UnityEngine::Rect;
            static fn get_safeArea_Injected(ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn get_width() -> i32;
            static fn set_fullScreen(value: bool);
        }
    }
}
