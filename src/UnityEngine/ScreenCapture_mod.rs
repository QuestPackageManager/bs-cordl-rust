use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScreenCapture")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScreenCapture", feature = "UnityEngine+ScreenCapture")]
    class ScreenCapture: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ScreenCapture+StereoScreenCaptureMode")]
            pub StereoScreenCaptureMode = crate::UnityEngine::ScreenCapture_StereoScreenCaptureMode;
        }
        methods {
            static fn CaptureScreenshot_Il2CppString0(filename: __il::Gc<__il::Il2CppString>) = "CaptureScreenshot";
            static fn CaptureScreenshot_Injected(filename: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, superSize: i32, CaptureMode: crate::UnityEngine::ScreenCapture_StereoScreenCaptureMode);
            static fn CaptureScreenshot_i32_ScreenCapture_StereoScreenCaptureMode1(filename: __il::Gc<__il::Il2CppString>, superSize: i32, CaptureMode: crate::UnityEngine::ScreenCapture_StereoScreenCaptureMode) = "CaptureScreenshot";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ScreenCapture+StereoScreenCaptureMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScreenCapture/StereoScreenCaptureMode")]
    enum ScreenCapture_StereoScreenCaptureMode: i32 {
        BothEyes = 3i32,
        LeftEye = 1i32,
        MotionVectors = 4i32,
        RightEye = 2i32,
    }
}
