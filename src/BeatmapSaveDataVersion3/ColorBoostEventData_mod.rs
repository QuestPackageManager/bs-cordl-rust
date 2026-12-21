use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+ColorBoostEventData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "ColorBoostEventData", feature = "BeatmapSaveDataVersion3+ColorBoostEventData")]
    class ColorBoostEventData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14 {
        fields {
            pub o: bool,
        }
        methods {
            ctor fn New(beat: f32, boost: bool);
            inst fn _ctor(beat: f32, boost: bool) = ".ctor";
            inst fn get_boost() -> bool;
        }
    }
}
