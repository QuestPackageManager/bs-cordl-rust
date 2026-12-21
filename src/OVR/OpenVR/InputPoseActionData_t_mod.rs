use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+InputPoseActionData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "InputPoseActionData_t", feature = "OVR+OpenVR+InputPoseActionData_t")]
    struct InputPoseActionData_t {
        fields {
            pub bActive: bool,
            pub activeOrigin: u64,
            pub pose: crate::OVR::OpenVR::TrackedDevicePose_t,
        }
    }
}
