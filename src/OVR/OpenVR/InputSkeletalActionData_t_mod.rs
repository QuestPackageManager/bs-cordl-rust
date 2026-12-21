use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+InputSkeletalActionData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "InputSkeletalActionData_t", feature = "OVR+OpenVR+InputSkeletalActionData_t")]
    struct InputSkeletalActionData_t {
        fields {
            pub bActive: bool,
            pub activeOrigin: u64,
            pub boneCount: u32,
        }
    }
}
