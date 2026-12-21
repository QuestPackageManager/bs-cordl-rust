use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_HapticVibration_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_HapticVibration_t", feature = "OVR+OpenVR+VREvent_HapticVibration_t")]
    struct VREvent_HapticVibration_t {
        fields {
            pub containerHandle: u64,
            pub componentHandle: u64,
            pub fDurationSeconds: f32,
            pub fFrequency: f32,
            pub fAmplitude: f32,
        }
    }
}
