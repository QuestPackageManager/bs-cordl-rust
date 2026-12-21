use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+EventBoxGroupType")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "EventBoxGroupType")]
    enum EventBoxGroupType: i32 {
        Color = 1i32,
        FloatFx = 4i32,
        None = 0i32,
        Rotation = 2i32,
        Translation = 3i32,
    }
}
