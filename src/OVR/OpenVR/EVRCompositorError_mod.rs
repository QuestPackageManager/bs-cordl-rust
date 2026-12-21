use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRCompositorError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRCompositorError")]
    enum EVRCompositorError: i32 {
        AlreadySubmitted = 108i32,
        DoNotHaveFocus = 101i32,
        IncompatibleVersion = 100i32,
        IndexOutOfRange = 107i32,
        InvalidBounds = 109i32,
        InvalidTexture = 102i32,
        IsNotSceneApplication = 103i32,
        None = 0i32,
        RequestFailed = 1i32,
        SharedTexturesNotSupported = 106i32,
        TextureIsOnWrongDevice = 104i32,
        TextureUsesUnsupportedFormat = 105i32,
    }
}
