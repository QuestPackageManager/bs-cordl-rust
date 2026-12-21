use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventTransitionType")]
cordl_type! {
    #[il2cpp("", "BeatmapEventTransitionType")]
    enum BeatmapEventTransitionType: i32 {
        Extend = 2i32,
        Instant = 0i32,
        Interpolate = 1i32,
    }
}
