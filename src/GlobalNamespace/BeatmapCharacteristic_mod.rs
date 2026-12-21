use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristic")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristic")]
    enum BeatmapCharacteristic: i32 {
        Degree360 = 4i32,
        Degree90 = 5i32,
        Legacy = 2i32,
        NoArrows = 3i32,
        OneSaber = 1i32,
        Standard = 0i32,
    }
}
