use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSpatialAnchors")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSpatialAnchors", feature = "OVR+OpenVR+CVRSpatialAnchors")]
    class CVRSpatialAnchors: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRSpatialAnchors,
        }
        methods {
            inst fn CreateSpatialAnchorFromDescriptor(pchDescriptor: __il::Gc<__il::Il2CppString>, pHandleOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            inst fn CreateSpatialAnchorFromPose(unDeviceIndex: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPose: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>, pHandleOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            inst fn GetSpatialAnchorDescriptor(unHandle: u32, pchDescriptorOut: __il::Gc<crate::System::Text::StringBuilder>, punDescriptorBufferLenInOut: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            inst fn GetSpatialAnchorPose(unHandle: u32, eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pPoseOut: __il::ByRefMut<crate::OVR::OpenVR::SpatialAnchorPose_t>) -> crate::OVR::OpenVR::EVRSpatialAnchorError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
