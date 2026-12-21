use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightColorEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightColorEventBox", feature = "BeatmapSaveDataVersion3+LightColorEventBox")]
    class LightColorEventBox: crate::BeatmapSaveDataVersion3::EventBox {
        fields {
            pub r: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub b: i32,
            pub i: crate::BeatmapSaveDataCommon::EaseType,
            pub e: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorBaseData>>>,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, brightnessDistributionParam: f32, brightnessDistributionShouldAffectFirstBaseEvent: bool, brightnessDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, brightnessDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, lightColorBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorBaseData>>>);
            inst fn _ctor(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, brightnessDistributionParam: f32, brightnessDistributionShouldAffectFirstBaseEvent: bool, brightnessDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, brightnessDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, lightColorBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorBaseData>>>) = ".ctor";
            inst fn get_brightnessDistributionEaseType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_brightnessDistributionParam() -> f32;
            inst fn get_brightnessDistributionParamType() -> crate::BeatmapSaveDataCommon::DistributionParamType;
            inst fn get_brightnessDistributionShouldAffectFirstBaseEvent() -> bool;
            inst fn get_lightColorBaseDataList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorBaseData>>>;
        }
    }
}
