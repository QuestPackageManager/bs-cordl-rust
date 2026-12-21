use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+BeatmapCharacteristic")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "BeatmapCharacteristic")]
    enum BeatmapCharacteristic: i32 {
        Circular360Degree = 2i32,
        Circular90Degree = 1i32,
        Legacy = 3i32,
        NoArrows = 4i32,
        OneColor = 5i32,
        Standard = 0i32,
    }
}
