use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LufsMetering+FilterCoefficients")]
cordl_type! {
    #[il2cpp("LufsMetering", "FilterCoefficients", feature = "LufsMetering+FilterCoefficients")]
    struct FilterCoefficients {
        fields {
            pub a0: f32,
            pub a1: f32,
            pub a2: f32,
            pub b0: f32,
            pub b1: f32,
            pub b2: f32,
        }
    }
}
