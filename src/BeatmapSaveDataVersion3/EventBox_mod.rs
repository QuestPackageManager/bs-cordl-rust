use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+EventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "EventBox", feature = "BeatmapSaveDataVersion3+EventBox")]
    class EventBox: __il::Il2CppObject, contract = EventBox_Methods {
        fields {
            pub f: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>,
            pub w: f32,
            pub d: crate::BeatmapSaveDataCommon::DistributionParamType,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType);
            inst fn _ctor(indexFilter: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::BeatmapSaveDataCommon::DistributionParamType) = ".ctor";
            inst fn get_beatDistributionParam() -> f32;
            inst fn get_beatDistributionParamType() -> crate::BeatmapSaveDataCommon::DistributionParamType;
            inst fn get_indexFilter() -> __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>;
        }
    }
}
