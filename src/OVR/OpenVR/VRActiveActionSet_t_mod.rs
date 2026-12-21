use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRActiveActionSet_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRActiveActionSet_t", feature = "OVR+OpenVR+VRActiveActionSet_t")]
    struct VRActiveActionSet_t {
        fields {
            pub ulActionSet: u64,
            pub ulRestrictedToDevice: u64,
            pub ulSecondaryActionSet: u64,
            pub unPadding: u32,
            pub nPriority: i32,
        }
    }
}
