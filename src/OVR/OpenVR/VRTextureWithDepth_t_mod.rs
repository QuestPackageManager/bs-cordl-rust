use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRTextureWithDepth_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRTextureWithDepth_t", feature = "OVR+OpenVR+VRTextureWithDepth_t")]
    struct VRTextureWithDepth_t {
        fields {
            pub depth: crate::OVR::OpenVR::VRTextureDepthInfo_t,
        }
    }
}
