use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRTrackedCamera")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRTrackedCamera", feature = "OVR+OpenVR+CVRTrackedCamera")]
    class CVRTrackedCamera: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRTrackedCamera,
        }
        methods {
            inst fn AcquireVideoStreamingService(nDeviceIndex: u32, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetCameraErrorNameFromEnum(eCameraError: crate::OVR::OpenVR::EVRTrackedCameraError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetCameraFrameSize(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, pnFrameBufferSize: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetCameraIntrinsics(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFocalLength: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetCameraProjection(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, flZNear: f32, flZFar: f32, pProjection: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix44_t>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetVideoStreamFrameBuffer(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFrameBuffer: crate::System::IntPtr, nFrameBufferSize: u32, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetVideoStreamTextureD3D11(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetVideoStreamTextureGL(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pglTextureId: __il::ByRefMut<u32>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn GetVideoStreamTextureSize(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn HasCamera(nDeviceIndex: u32, pHasCamera: __il::ByRefMut<bool>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn ReleaseVideoStreamTextureGL(hTrackedCamera: u64, glTextureId: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn ReleaseVideoStreamingService(hTrackedCamera: u64) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
