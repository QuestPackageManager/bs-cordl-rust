use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRTrackedCameraError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRTrackedCameraError")]
    enum EVRTrackedCameraError: i32 {
        None = 0i32,
        OperationFailed = 100i32,
        InvalidHandle = 101i32,
        InvalidFrameHeaderVersion = 102i32,
        OutOfHandles = 103i32,
        IPCFailure = 104i32,
        NotSupportedForThisDevice = 105i32,
        SharedMemoryFailure = 106i32,
        FrameBufferingFailure = 107i32,
        StreamSetupFailure = 108i32,
        InvalidGLTextureId = 109i32,
        InvalidSharedTextureHandle = 110i32,
        FailedToGetGLTextureId = 111i32,
        SharedTextureFailure = 112i32,
        NoFrameAvailable = 113i32,
        InvalidArgument = 114i32,
        InvalidFrameBufferSize = 115i32,
    }
}
