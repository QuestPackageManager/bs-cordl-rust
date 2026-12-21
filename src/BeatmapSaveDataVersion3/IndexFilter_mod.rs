use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+IndexFilter")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "IndexFilter", feature = "BeatmapSaveDataVersion3+IndexFilter")]
    class IndexFilter: __il::Il2CppObject {
        fields {
            pub f: crate::BeatmapSaveDataCommon::IndexFilterType,
            pub p: i32,
            pub t: i32,
            pub r: i32,
            pub c: i32,
            pub n: crate::BeatmapSaveDataCommon::IndexFilterRandomType,
            pub s: i32,
            pub l: f32,
            pub d: crate::BeatmapSaveDataCommon::IndexFilterLimitAlsoAffectsType,
        }
        methods {
            static fn CreateDivisionIndexFilter(numberOfSections: i32, divisionIdx: i32, reversed: bool) -> __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>;
            static fn CreateForExtension() -> __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>;
            static fn CreateStepFilter(offset: i32, step: i32, reversed: bool) -> __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>;
            ctor fn New_IndexFilter1(other: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>);
            ctor fn New_IndexFilterType_i32_i32__cordl_bool_IndexFilterRandomType_i32_i32_f32_IndexFilterLimitAlsoAffectsType0(_cordl_type: crate::BeatmapSaveDataCommon::IndexFilterType, param0: i32, param1: i32, reversed: bool, random: crate::BeatmapSaveDataCommon::IndexFilterRandomType, seed: i32, chunks: i32, limit: f32, limitAlsoAffectsType: crate::BeatmapSaveDataCommon::IndexFilterLimitAlsoAffectsType);
            inst fn _ctor_IndexFilter1(other: __il::Gc<crate::BeatmapSaveDataVersion3::IndexFilter>) = ".ctor";
            inst fn _ctor_IndexFilterType_i32_i32__cordl_bool_IndexFilterRandomType_i32_i32_f32_IndexFilterLimitAlsoAffectsType0(_cordl_type: crate::BeatmapSaveDataCommon::IndexFilterType, param0: i32, param1: i32, reversed: bool, random: crate::BeatmapSaveDataCommon::IndexFilterRandomType, seed: i32, chunks: i32, limit: f32, limitAlsoAffectsType: crate::BeatmapSaveDataCommon::IndexFilterLimitAlsoAffectsType) = ".ctor";
            inst fn get_chunks() -> i32;
            inst fn get_limit() -> f32;
            inst fn get_limitAlsoAffectsType() -> crate::BeatmapSaveDataCommon::IndexFilterLimitAlsoAffectsType;
            inst fn get_param0() -> i32;
            inst fn get_param1() -> i32;
            inst fn get_random() -> crate::BeatmapSaveDataCommon::IndexFilterRandomType;
            inst fn get_reversed() -> bool;
            inst fn get_seed() -> i32;
            inst fn get_type() -> crate::BeatmapSaveDataCommon::IndexFilterType;
        }
    }
}
