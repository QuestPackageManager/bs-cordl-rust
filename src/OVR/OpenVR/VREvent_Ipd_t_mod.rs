use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Ipd_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Ipd_t", feature = "OVR+OpenVR+VREvent_Ipd_t")]
    struct VREvent_Ipd_t {
        fields {
            pub ipdMeters: f32,
        }
    }
}
