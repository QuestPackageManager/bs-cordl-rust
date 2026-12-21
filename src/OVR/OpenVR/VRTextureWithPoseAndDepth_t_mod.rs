use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRTextureWithPoseAndDepth_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRTextureWithPoseAndDepth_t", feature = "OVR+OpenVR+VRTextureWithPoseAndDepth_t")]
    struct VRTextureWithPoseAndDepth_t {
        fields {
            pub depth: crate::OVR::OpenVR::VRTextureDepthInfo_t,
        }
    }
}
