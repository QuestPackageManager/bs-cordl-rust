use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+SliderData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "SliderData", feature = "BeatmapSaveDataVersion3+SliderData")]
    class SliderData: crate::BeatmapSaveDataVersion3::BaseSliderData {
        fields {
            pub mu: f32,
            pub tmu: f32,
            pub tc: crate::BeatmapSaveDataCommon::NoteCutDirection,
            pub m: crate::BeatmapSaveDataCommon::SliderMidAnchorMode,
        }
        methods {
            ctor fn New(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headControlPointLengthMultiplier: f32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode);
            inst fn _ctor(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headControlPointLengthMultiplier: f32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode) = ".ctor";
            inst fn get_headControlPointLengthMultiplier() -> f32;
            inst fn get_sliderMidAnchorMode() -> crate::BeatmapSaveDataCommon::SliderMidAnchorMode;
            inst fn get_tailControlPointLengthMultiplier() -> f32;
            inst fn get_tailCutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
        }
    }
}
