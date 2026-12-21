use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioSourceCurveType")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioSourceCurveType")]
    enum AudioSourceCurveType: i32 {
        CustomRolloff = 0i32,
        ReverbZoneMix = 2i32,
        SpatialBlend = 1i32,
        Spread = 3i32,
    }
}
