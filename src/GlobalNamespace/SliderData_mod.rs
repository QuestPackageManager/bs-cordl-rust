use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderData")]
cordl_type! {
    #[il2cpp("", "SliderData", feature = "SliderData")]
    class SliderData: crate::GlobalNamespace::BeatmapObjectData {
        fields {
            pub _colorType_k__BackingField: crate::GlobalNamespace::ColorType,
            pub _sliderType_k__BackingField: crate::GlobalNamespace::SliderData_Type,
            pub _hasHeadNote_k__BackingField: bool,
            pub _hasHeadSlider_k__BackingField: bool,
            pub _headControlPointLengthMultiplier_k__BackingField: f32,
            pub _headLineIndex_k__BackingField: i32,
            pub _headLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _headBeforeJumpLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _headCutDirection_k__BackingField: crate::GlobalNamespace::NoteCutDirection,
            pub _headCutDirectionAngleOffset_k__BackingField: f32,
            pub _hasTailNote_k__BackingField: bool,
            pub _hasTailSlider_k__BackingField: bool,
            pub _tailTime_k__BackingField: f32,
            pub _tailRotation_k__BackingField: i32,
            pub _tailLineIndex_k__BackingField: i32,
            pub _tailControlPointLengthMultiplier_k__BackingField: f32,
            pub _tailLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _tailBeforeJumpLineLayer_k__BackingField: crate::GlobalNamespace::NoteLineLayer,
            pub _tailCutDirection_k__BackingField: crate::GlobalNamespace::NoteCutDirection,
            pub _tailCutDirectionAngleOffset_k__BackingField: f32,
            pub _midAnchorMode_k__BackingField: crate::GlobalNamespace::SliderMidAnchorMode,
            pub _sliceCount_k__BackingField: i32,
            pub _squishAmount_k__BackingField: f32,
        }
        types {
            #[cfg(feature = "SliderData+Type")]
            pub Type = crate::GlobalNamespace::SliderData_Type;
        }
        methods {
            static fn CreateBurstSliderData(colorType: crate::GlobalNamespace::ColorType, headTime: f32, headBeat: f32, headRotation: i32, headLineIndex: i32, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, headCutDirection: crate::GlobalNamespace::NoteCutDirection, tailTime: f32, tailRotation: i32, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, sliceCount: i32, squishAmount: f32) -> __il::Gc<crate::GlobalNamespace::SliderData>;
            static fn CreateSliderData(colorType: crate::GlobalNamespace::ColorType, headTime: f32, headBeat: f32, headRotation: i32, headLineIndex: i32, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::GlobalNamespace::NoteCutDirection, tailTime: f32, tailRotation: i32, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, midAnchorMode: crate::GlobalNamespace::SliderMidAnchorMode) -> __il::Gc<crate::GlobalNamespace::SliderData>;
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn Mirror(lineCount: i32);
            ctor fn New(sliderType: crate::GlobalNamespace::SliderData_Type, colorType: crate::GlobalNamespace::ColorType, hasHeadNote: bool, headTime: f32, headBeat: f32, headRotation: i32, headLineIndex: i32, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::GlobalNamespace::NoteCutDirection, headCutDirectionAngleOffset: f32, hasTailNote: bool, tailTime: f32, tailRotation: i32, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, tailCutDirectionAngleOffset: f32, midAnchorMode: crate::GlobalNamespace::SliderMidAnchorMode, sliceCount: i32, squishAmount: f32);
            inst fn SetHasHeadNote(hasHeadNote: bool);
            inst fn SetHasHeadSlider(hasHeadSlider: bool);
            inst fn SetHasTailNote(hasTailNote: bool);
            inst fn SetHasTailSlider(hasTailSlider: bool);
            inst fn SetHeadBeforeJumpLineLayer(lineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn SetHeadCutDirectionAngleOffset(headCutDirectionAngleOffset: f32);
            inst fn SetTailBeforeJumpLineLayer(lineLayer: crate::GlobalNamespace::NoteLineLayer);
            inst fn SetTailCutDirectionAngleOffset(tailCutDirectionAngleOffset: f32);
            static fn SubtypeIdentifier(colorType: crate::GlobalNamespace::ColorType) -> i32;
            inst fn _ctor(sliderType: crate::GlobalNamespace::SliderData_Type, colorType: crate::GlobalNamespace::ColorType, hasHeadNote: bool, headTime: f32, headBeat: f32, headRotation: i32, headLineIndex: i32, headLineLayer: crate::GlobalNamespace::NoteLineLayer, headBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, headControlPointLengthMultiplier: f32, headCutDirection: crate::GlobalNamespace::NoteCutDirection, headCutDirectionAngleOffset: f32, hasTailNote: bool, tailTime: f32, tailRotation: i32, tailLineIndex: i32, tailLineLayer: crate::GlobalNamespace::NoteLineLayer, tailBeforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer, tailControlPointLengthMultiplier: f32, tailCutDirection: crate::GlobalNamespace::NoteCutDirection, tailCutDirectionAngleOffset: f32, midAnchorMode: crate::GlobalNamespace::SliderMidAnchorMode, sliceCount: i32, squishAmount: f32) = ".ctor";
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_cuttableSliceCount() -> i32;
            inst fn get_hasHeadNote() -> bool;
            inst fn get_hasHeadSlider() -> bool;
            inst fn get_hasTailNote() -> bool;
            inst fn get_hasTailSlider() -> bool;
            inst fn get_headBeforeJumpLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_headControlPointLengthMultiplier() -> f32;
            inst fn get_headCutDirection() -> crate::GlobalNamespace::NoteCutDirection;
            inst fn get_headCutDirectionAngleOffset() -> f32;
            inst fn get_headLineIndex() -> i32;
            inst fn get_headLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_midAnchorMode() -> crate::GlobalNamespace::SliderMidAnchorMode;
            inst fn get_sliceCount() -> i32;
            inst fn get_sliderType() -> crate::GlobalNamespace::SliderData_Type;
            inst fn get_squishAmount() -> f32;
            virtual(5) fn get_subtypeGroupIdentifier() -> i32;
            inst fn get_tailBeforeJumpLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_tailControlPointLengthMultiplier() -> f32;
            inst fn get_tailCutDirection() -> crate::GlobalNamespace::NoteCutDirection;
            inst fn get_tailCutDirectionAngleOffset() -> f32;
            inst fn get_tailLineIndex() -> i32;
            inst fn get_tailLineLayer() -> crate::GlobalNamespace::NoteLineLayer;
            inst fn get_tailRotation() -> i32;
            inst fn get_tailTime() -> f32;
            inst fn set_colorType(value: crate::GlobalNamespace::ColorType);
            inst fn set_hasHeadNote(value: bool);
            inst fn set_hasHeadSlider(value: bool);
            inst fn set_hasTailNote(value: bool);
            inst fn set_hasTailSlider(value: bool);
            inst fn set_headBeforeJumpLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_headControlPointLengthMultiplier(value: f32);
            inst fn set_headCutDirection(value: crate::GlobalNamespace::NoteCutDirection);
            inst fn set_headCutDirectionAngleOffset(value: f32);
            inst fn set_headLineIndex(value: i32);
            inst fn set_headLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_midAnchorMode(value: crate::GlobalNamespace::SliderMidAnchorMode);
            inst fn set_sliceCount(value: i32);
            inst fn set_sliderType(value: crate::GlobalNamespace::SliderData_Type);
            inst fn set_squishAmount(value: f32);
            inst fn set_tailBeforeJumpLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_tailControlPointLengthMultiplier(value: f32);
            inst fn set_tailCutDirection(value: crate::GlobalNamespace::NoteCutDirection);
            inst fn set_tailCutDirectionAngleOffset(value: f32);
            inst fn set_tailLineIndex(value: i32);
            inst fn set_tailLineLayer(value: crate::GlobalNamespace::NoteLineLayer);
            inst fn set_tailRotation(value: i32);
            inst fn set_tailTime(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_SliderData+Type")]
cordl_type! {
    #[il2cpp("", "SliderData/Type")]
    enum SliderData_Type: i32 {
        Burst = 1i32,
        Normal = 0i32,
    }
}
