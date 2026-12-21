use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+SliderData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "SliderData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+SliderData")]
    class SliderData: crate::BeatmapSaveDataVersion2_6_0AndEarlier::BeatmapSaveDataItem {
        fields {
            pub _colorType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ColorType,
            pub _headTime: f32,
            pub _headLineIndex: i32,
            pub _headLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer,
            pub _headControlPointLengthMultiplier: f32,
            pub _headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection,
            pub _tailTime: f32,
            pub _tailLineIndex: i32,
            pub _tailLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer,
            pub _tailControlPointLengthMultiplier: f32,
            pub _tailCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection,
            pub _sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode,
        }
        methods {
            ctor fn New(colorType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ColorType, headTime: f32, headLineIndex: i32, headLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailTime: f32, tailLineIndex: i32, tailLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode);
            inst fn _ctor(colorType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ColorType, headTime: f32, headLineIndex: i32, headLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailTime: f32, tailLineIndex: i32, tailLineLayer: crate::BeatmapSaveDataCommon::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode) = ".ctor";
            inst fn get_colorType() -> crate::BeatmapSaveDataVersion2_6_0AndEarlier::ColorType;
            inst fn get_headControlPointLengthMultiplier() -> f32;
            inst fn get_headCutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
            inst fn get_headLineIndex() -> i32;
            inst fn get_headLineLayer() -> crate::BeatmapSaveDataCommon::NoteLineLayer;
            inst fn get_sliderMidAnchorMode() -> crate::BeatmapSaveDataCommon::SliderMidAnchorMode;
            inst fn get_tailControlPointLengthMultiplier() -> f32;
            inst fn get_tailCutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
            inst fn get_tailLineIndex() -> i32;
            inst fn get_tailLineLayer() -> crate::BeatmapSaveDataCommon::NoteLineLayer;
            inst fn get_tailTime() -> f32;
            virtual(7) fn get_time() -> f32;
        }
    }
}
