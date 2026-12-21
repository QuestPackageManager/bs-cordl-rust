use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRScreenshotError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRScreenshotError")]
    enum EVRScreenshotError: i32 {
        BufferTooSmall = 102i32,
        IncompatibleVersion = 100i32,
        None = 0i32,
        NotFound = 101i32,
        RequestFailed = 1i32,
        ScreenshotAlreadyInProgress = 108i32,
    }
}
