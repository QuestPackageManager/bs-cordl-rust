use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+FxEventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "FxEventBox", feature = "BeatmapSaveDataVersion3+FxEventBox")]
    class FxEventBox: crate::BeatmapSaveDataVersion3::EventBox {
        fields {
            pub l: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub s: f32,
            pub t: crate::BeatmapSaveDataCommon::DistributionParamType,
            pub i: crate::BeatmapSaveDataCommon::EaseType,
            pub b: i32,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, vfxDistributionParam: f32, vfxDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, vfxDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, vfxDistributionShouldAffectFirstBaseEvent: bool, effectsBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn _ctor(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, vfxDistributionParam: f32, vfxDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType, vfxDistributionEaseType: crate::BeatmapSaveDataCommon::EaseType, vfxDistributionShouldAffectFirstBaseEvent: bool, effectsBaseDataList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = ".ctor";
            inst fn get_vfxBaseDataList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<i32>>;
            inst fn get_vfxDistributionEaseType() -> crate::BeatmapSaveDataCommon::EaseType;
            inst fn get_vfxDistributionParam() -> f32;
            inst fn get_vfxDistributionParamType() -> crate::BeatmapSaveDataCommon::DistributionParamType;
            inst fn get_vfxDistributionShouldAffectFirstBaseEvent() -> bool;
        }
    }
}
