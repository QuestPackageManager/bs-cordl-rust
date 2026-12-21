use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+LightType")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "LightType")]
    enum LightType: u8 {
        Directional = 0u8,
        Disc = 4u8,
        Point = 1u8,
        Rectangle = 3u8,
        Spot = 2u8,
        SpotBoxShape = 6u8,
        SpotPyramidShape = 5u8,
    }
}
