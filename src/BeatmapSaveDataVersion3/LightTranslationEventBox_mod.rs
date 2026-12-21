use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightTranslationEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightTranslationEventBox", feature = "BeatmapSaveDataVersion3+LightTranslationEventBox")]
    class LightTranslationEventBox: crate::BeatmapSaveDataVersion3::EventBox {
        fields {
            pub s: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub a: crate::BeatmapSaveDataCommon::Axis,
            pub r: i32,
            pub b: i32,
            pub i: crate::BeatmapSaveDataCommon::EaseType,
            pub l: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationBaseData>>>,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, gapDistributionParam: f32, gapDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, gapDistributionShouldAffectFirstBaseEvent: bool, gapDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, axis: crate::BeatmapSaveDataCommon::Axis, flipTranslation: bool, lightTranslationBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationBaseData>>>);
            inst fn _ctor(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, gapDistributionParam: f32, gapDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, gapDistributionShouldAffectFirstBaseEvent: bool, gapDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, axis: crate::BeatmapSaveDataCommon::Axis, flipTranslation: bool, lightTranslationBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationBaseData>>>) = ".ctor";
            inst fn get_axis() -> crate::BeatmapSaveDataCommon::Axis;
            inst fn get_flipTranslation() -> bool;
            inst fn get_gapDistributionEaseType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_gapDistributionParam() -> f32;
            inst fn get_gapDistributionParamType() -> crate::BeatmapSaveDataCommon::DistributionParamType;
            inst fn get_gapDistributionShouldAffectFirstBaseEvent() -> bool;
            inst fn get_lightTranslationBaseDataList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationBaseData>>>;
        }
    }
}
