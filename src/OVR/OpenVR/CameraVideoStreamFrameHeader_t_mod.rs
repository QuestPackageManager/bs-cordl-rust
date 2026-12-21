use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CameraVideoStreamFrameHeader_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CameraVideoStreamFrameHeader_t", feature = "OVR+OpenVR+CameraVideoStreamFrameHeader_t")]
    struct CameraVideoStreamFrameHeader_t {
        fields {
            pub eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType,
            pub nWidth: u32,
            pub nHeight: u32,
            pub nBytesPerPixel: u32,
            pub nFrameSequence: u32,
            pub standingTrackedDevicePose: crate::OVR::OpenVR::TrackedDevicePose_t,
        }
    }
}
