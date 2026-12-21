use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera", feature = "OVR+OpenVR+IVRTrackedCamera")]
    struct IVRTrackedCamera {
        fields {
            pub GetCameraErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetCameraErrorNameFromEnum>,
            pub HasCamera: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__HasCamera>,
            pub GetCameraFrameSize: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetCameraFrameSize>,
            pub GetCameraIntrinsics: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetCameraIntrinsics>,
            pub GetCameraProjection: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetCameraProjection>,
            pub AcquireVideoStreamingService: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__AcquireVideoStreamingService>,
            pub ReleaseVideoStreamingService: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__ReleaseVideoStreamingService>,
            pub GetVideoStreamFrameBuffer: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamFrameBuffer>,
            pub GetVideoStreamTextureSize: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureSize>,
            pub GetVideoStreamTextureD3D11: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureD3D11>,
            pub GetVideoStreamTextureGL: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureGL>,
            pub ReleaseVideoStreamTextureGL: __il::Gc<crate::OVR::OpenVR::IVRTrackedCamera__ReleaseVideoStreamTextureGL>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_AcquireVideoStreamingService")]
            pub _AcquireVideoStreamingService = crate::OVR::OpenVR::IVRTrackedCamera__AcquireVideoStreamingService;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraErrorNameFromEnum")]
            pub _GetCameraErrorNameFromEnum = crate::OVR::OpenVR::IVRTrackedCamera__GetCameraErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraFrameSize")]
            pub _GetCameraFrameSize = crate::OVR::OpenVR::IVRTrackedCamera__GetCameraFrameSize;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraIntrinsics")]
            pub _GetCameraIntrinsics = crate::OVR::OpenVR::IVRTrackedCamera__GetCameraIntrinsics;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraProjection")]
            pub _GetCameraProjection = crate::OVR::OpenVR::IVRTrackedCamera__GetCameraProjection;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamFrameBuffer")]
            pub _GetVideoStreamFrameBuffer = crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamFrameBuffer;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureD3D11")]
            pub _GetVideoStreamTextureD3D11 = crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureD3D11;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureGL")]
            pub _GetVideoStreamTextureGL = crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureGL;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureSize")]
            pub _GetVideoStreamTextureSize = crate::OVR::OpenVR::IVRTrackedCamera__GetVideoStreamTextureSize;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_HasCamera")]
            pub _HasCamera = crate::OVR::OpenVR::IVRTrackedCamera__HasCamera;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamTextureGL")]
            pub _ReleaseVideoStreamTextureGL = crate::OVR::OpenVR::IVRTrackedCamera__ReleaseVideoStreamTextureGL;
            #[cfg(feature = "OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamingService")]
            pub _ReleaseVideoStreamingService = crate::OVR::OpenVR::IVRTrackedCamera__ReleaseVideoStreamingService;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_AcquireVideoStreamingService")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_AcquireVideoStreamingService", feature = "OVR+OpenVR+IVRTrackedCamera+_AcquireVideoStreamingService")]
    class IVRTrackedCamera__AcquireVideoStreamingService: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, pHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, pHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetCameraErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetCameraErrorNameFromEnum", feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraErrorNameFromEnum")]
    class IVRTrackedCamera__GetCameraErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eCameraError: crate::OVR::OpenVR::EVRTrackedCameraError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(eCameraError: crate::OVR::OpenVR::EVRTrackedCameraError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetCameraFrameSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetCameraFrameSize", feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraFrameSize")]
    class IVRTrackedCamera__GetCameraFrameSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, pnFrameBufferSize: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, pnFrameBufferSize: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, pnFrameBufferSize: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetCameraIntrinsics")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetCameraIntrinsics", feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraIntrinsics")]
    class IVRTrackedCamera__GetCameraIntrinsics: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFocalLength: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pFocalLength: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFocalLength: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetCameraProjection")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetCameraProjection", feature = "OVR+OpenVR+IVRTrackedCamera+_GetCameraProjection")]
    class IVRTrackedCamera__GetCameraProjection: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, flZNear: f32, flZFar: f32, pProjection: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix44_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pProjection: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix44_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, flZNear: f32, flZFar: f32, pProjection: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix44_t>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamFrameBuffer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetVideoStreamFrameBuffer", feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamFrameBuffer")]
    class IVRTrackedCamera__GetVideoStreamFrameBuffer: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFrameBuffer: crate::System::IntPtr, nFrameBufferSize: u32, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pFrameBuffer: crate::System::IntPtr, nFrameBufferSize: u32, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureD3D11")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetVideoStreamTextureD3D11", feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureD3D11")]
    class IVRTrackedCamera__GetVideoStreamTextureD3D11: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureGL")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetVideoStreamTextureGL", feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureGL")]
    class IVRTrackedCamera__GetVideoStreamTextureGL: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pglTextureId: __il::ByRefMut<u32>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pglTextureId: __il::ByRefMut<u32>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(hTrackedCamera: u64, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pglTextureId: __il::ByRefMut<u32>, pFrameHeader: __il::ByRefMut<crate::OVR::OpenVR::CameraVideoStreamFrameHeader_t>, nFrameHeaderSize: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_GetVideoStreamTextureSize", feature = "OVR+OpenVR+IVRTrackedCamera+_GetVideoStreamTextureSize")]
    class IVRTrackedCamera__GetVideoStreamTextureSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, eFrameType: crate::OVR::OpenVR::EVRTrackedCameraFrameType, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_HasCamera")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_HasCamera", feature = "OVR+OpenVR+IVRTrackedCamera+_HasCamera")]
    class IVRTrackedCamera__HasCamera: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDeviceIndex: u32, pHasCamera: __il::ByRefMut<bool>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHasCamera: __il::ByRefMut<bool>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(nDeviceIndex: u32, pHasCamera: __il::ByRefMut<bool>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamTextureGL")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_ReleaseVideoStreamTextureGL", feature = "OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamTextureGL")]
    class IVRTrackedCamera__ReleaseVideoStreamTextureGL: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hTrackedCamera: u64, glTextureId: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(hTrackedCamera: u64, glTextureId: u32) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamingService")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRTrackedCamera/_ReleaseVideoStreamingService", feature = "OVR+OpenVR+IVRTrackedCamera+_ReleaseVideoStreamingService")]
    class IVRTrackedCamera__ReleaseVideoStreamingService: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hTrackedCamera: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            virtual(13) fn Invoke(hTrackedCamera: u64) -> crate::OVR::OpenVR::EVRTrackedCameraError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
