use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+DistortionCoordinates_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "DistortionCoordinates_t", feature = "OVR+OpenVR+DistortionCoordinates_t")]
    struct DistortionCoordinates_t {
        fields {
            pub rfRed0: f32,
            pub rfRed1: f32,
            pub rfGreen0: f32,
            pub rfGreen1: f32,
            pub rfBlue0: f32,
            pub rfBlue1: f32,
        }
    }
}
