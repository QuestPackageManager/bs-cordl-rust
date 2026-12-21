use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRBoneTransform_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRBoneTransform_t", feature = "OVR+OpenVR+VRBoneTransform_t")]
    struct VRBoneTransform_t {
        fields {
            pub position: crate::OVR::OpenVR::HmdVector4_t,
            pub orientation: crate::OVR::OpenVR::HmdQuaternionf_t,
        }
    }
}
