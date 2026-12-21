use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRTextureDepthInfo_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRTextureDepthInfo_t", feature = "OVR+OpenVR+VRTextureDepthInfo_t")]
    struct VRTextureDepthInfo_t {
        fields {
            pub handle: crate::System::IntPtr,
            pub mProjection: crate::OVR::OpenVR::HmdMatrix44_t,
            pub vRange: crate::OVR::OpenVR::HmdVector2_t,
        }
    }
}
