use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+TransitionType")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "TransitionType")]
    enum TransitionType: i32 {
        Extend = 2i32,
        Instant = 0i32,
        Interpolate = 1i32,
    }
}
