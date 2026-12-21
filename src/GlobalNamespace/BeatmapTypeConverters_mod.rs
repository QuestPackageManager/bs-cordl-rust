use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapTypeConverters")]
cordl_type! {
    #[il2cpp("", "BeatmapTypeConverters", feature = "BeatmapTypeConverters")]
    class BeatmapTypeConverters: __il::Il2CppObject {
        methods {
            static fn ConvertBasicBeatmapEventType(beatmapEventType: crate::BeatmapSaveDataCommon::BeatmapEventType) -> crate::GlobalNamespace::BasicBeatmapEventType;
            static fn ConvertDistributionParamType(distributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType) -> crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType;
            static fn ConvertEaseType(easeType: crate::BeatmapSaveDataCommon::EaseType) -> crate::GlobalNamespace::EaseType;
            static fn ConvertEnvironmentColorType(environmentColorType: crate::BeatmapSaveDataCommon::EnvironmentColorType) -> crate::GlobalNamespace::EnvironmentColorType;
            static fn ConvertLightAxis(axis: crate::BeatmapSaveDataCommon::Axis) -> crate::GlobalNamespace::LightAxis;
            static fn ConvertLightRotationDirection(rotationDirection: crate::BeatmapSaveDataCommon::RotationDirection) -> crate::GlobalNamespace::LightRotationDirection;
            static fn ConvertNoteColorType_ColorType0(noteType: crate::BeatmapSaveDataVersion2_6_0AndEarlier::ColorType) -> crate::GlobalNamespace::ColorType = "ConvertNoteColorType";
            static fn ConvertNoteColorType_NoteColorType1(noteType: crate::BeatmapSaveDataCommon::NoteColorType) -> crate::GlobalNamespace::ColorType = "ConvertNoteColorType";
            static fn ConvertNoteCutDirection(noteCutDirection: crate::BeatmapSaveDataCommon::NoteCutDirection) -> crate::GlobalNamespace::NoteCutDirection;
            static fn ConvertNoteLineLayer_NoteLineLayer1(layer: crate::BeatmapSaveDataCommon::NoteLineLayer) -> crate::GlobalNamespace::NoteLineLayer = "ConvertNoteLineLayer";
            static fn ConvertNoteLineLayer_i32_0(layer: i32) -> crate::GlobalNamespace::NoteLineLayer = "ConvertNoteLineLayer";
            static fn ConvertObstacleLineLayer(layer: i32) -> crate::GlobalNamespace::NoteLineLayer;
            static fn ConvertOffsetDirection(offsetDirection: crate::BeatmapSaveDataCommon::OffsetDirection) -> crate::GlobalNamespace::OffsetDirection;
            static fn ConvertSliderDataType(sliderType: crate::BeatmapSaveDataVersion3::SliderType) -> crate::GlobalNamespace::SliderData_Type;
            static fn ConvertSliderMidAnchorMode(sliderMidAnchorMode: crate::BeatmapSaveDataCommon::SliderMidAnchorMode) -> crate::GlobalNamespace::SliderMidAnchorMode;
            static fn ConvertTransitionTypeToEaseType(transitionType: crate::BeatmapSaveDataVersion3::TransitionType) -> crate::GlobalNamespace::EaseType;
            static fn ConvertTransitionTypeToExtension(transitionType: crate::BeatmapSaveDataVersion3::TransitionType) -> bool;
        }
    }
}
