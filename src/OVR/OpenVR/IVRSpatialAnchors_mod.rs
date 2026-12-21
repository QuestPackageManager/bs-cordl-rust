use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSpatialAnchors")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSpatialAnchors", feature = "OVR+OpenVR+IVRSpatialAnchors")]
    struct IVRSpatialAnchors {
        fields {
            pub CreateSpatialAnchorFromDescriptor: __il::Gc<crate::OVR::OpenVR::IVRSpatialAnchors__CreateSpatialAnchorFromDescriptor>,
            pub CreateSpatialAnchorFromPose: __il::Gc<crate::OVR::OpenVR::IVRSpatialAnchors__CreateSpatialAnchorFromPose>,
            pub GetSpatialAnchorPose: __il::Gc<crate::OVR::OpenVR::IVRSpatialAnchors__GetSpatialAnchorPose>,
            pub GetSpatialAnchorDescriptor: __il::Gc<crate::OVR::OpenVR::IVRSpatialAnchors__GetSpatialAnchorDescriptor>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromDescriptor")]
            pub _CreateSpatialAnchorFromDescriptor = crate::OVR::OpenVR::IVRSpatialAnchors__CreateSpatialAnchorFromDescriptor;
            #[cfg(feature = "OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromPose")]
            pub _CreateSpatialAnchorFromPose = crate::OVR::OpenVR::IVRSpatialAnchors__CreateSpatialAnchorFromPose;
            #[cfg(feature = "OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorDescriptor")]
            pub _GetSpatialAnchorDescriptor = crate::OVR::OpenVR::IVRSpatialAnchors__GetSpatialAnchorDescriptor;
            #[cfg(feature = "OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorPose")]
            pub _GetSpatialAnchorPose = crate::OVR::OpenVR::IVRSpatialAnchors__GetSpatialAnchorPose;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromDescriptor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSpatialAnchors/_CreateSpatialAnchorFromDescriptor", feature = "OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromDescriptor")]
    class IVRSpatialAnchors__CreateSpatialAnchorFromDescriptor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchDescriptor: __il::Gc<__il::Il2CppString>, pHandleOut: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pHandleOut: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            virtual(13) fn Invoke(pchDescriptor: __il::Gc<__il::Il2CppString>, pHandleOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSpatialAnchors/_CreateSpatialAnchorFromPose", feature = "OVR+OpenVR+IVRSpatialAnchors+_CreateSpatialAnchorFromPose")]
    class IVRSpatialAnchors__CreateSpatialAnchorFromPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPose: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, pHandleOut: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pPose: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, pHandleOut: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            virtual(13) fn Invoke(unDeviceIndex: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPose: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, pHandleOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorDescriptor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSpatialAnchors/_GetSpatialAnchorDescriptor", feature = "OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorDescriptor")]
    class IVRSpatialAnchors__GetSpatialAnchorDescriptor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unHandle: u32, pchDescriptorOut: __il::Gc<crate::System::Text::StringBuilder>, punDescriptorBufferLenInOut: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punDescriptorBufferLenInOut: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            virtual(13) fn Invoke(unHandle: u32, pchDescriptorOut: __il::Gc<crate::System::Text::StringBuilder>, punDescriptorBufferLenInOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSpatialAnchors/_GetSpatialAnchorPose", feature = "OVR+OpenVR+IVRSpatialAnchors+_GetSpatialAnchorPose")]
    class IVRSpatialAnchors__GetSpatialAnchorPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unHandle: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPoseOut: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pPoseOut: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            virtual(13) fn Invoke(unHandle: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPoseOut: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
