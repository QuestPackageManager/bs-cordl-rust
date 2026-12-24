use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+BaseSliderData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "BaseSliderData", feature = "BeatmapSaveDataVersion3+BaseSliderData")]
    class BaseSliderData: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14, contract = BaseSliderData_Methods {
        fields {
            pub c: crate::BeatmapSaveDataCommon::NoteColorType,
            pub x: i32,
            pub y: i32,
            pub d: crate::BeatmapSaveDataCommon::NoteCutDirection,
            pub tb: f32,
            pub tx: i32,
            pub ty: i32,
        }
        methods {
            ctor fn New(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32);
            inst fn _ctor(colorType: crate::BeatmapSaveDataCommon::NoteColorType, headBeat: f32, headLine: i32, headLayer: i32, headCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection, tailBeat: f32, tailLine: i32, tailLayer: i32) = ".ctor";
            inst fn get_colorType() -> crate::BeatmapSaveDataCommon::NoteColorType;
            inst fn get_headCutDirection() -> crate::BeatmapSaveDataCommon::NoteCutDirection;
            inst fn get_headLayer() -> i32;
            inst fn get_headLine() -> i32;
            inst fn get_tailBeat() -> f32;
            inst fn get_tailLayer() -> i32;
            inst fn get_tailLine() -> i32;
        }
    }
}
