use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BurstSliderData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BurstSliderData", feature = "BeatmapSaveDataVersion3+BurstSliderData")]
    class BurstSliderData: crate::BeatmapSaveDataVersion3::BaseSliderData {
        fields {
            pub sc: i32,
            pub s: f32,
        }
        methods {
            ctor fn New(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32, sliceCount: i32, squishAmount: f32);
            inst fn _ctor(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32, sliceCount: i32, squishAmount: f32) = ".ctor";
            inst fn get_cuttableSlicesCount() -> i32;
            inst fn get_sliceCount() -> i32;
            inst fn get_squishAmount() -> f32;
        }
    }
}
