use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IndexFilter")]
cordl_type! {
    #[il2cpp("", "IndexFilter", feature = "IndexFilter")]
    class IndexFilter: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::ValueTuple_3<i32, i32, i32>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::ValueTuple_3<i32, i32, i32>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _random: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType,
            pub _seed: i32,
            pub _groupSize: i32,
            pub _chunkSize: i32,
            pub _visibleCount: i32,
            pub _limitAlsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType,
            pub _start: i32,
            pub _step: i32,
            pub _count: i32,
        }
        types {
            #[cfg(feature = "IndexFilter+IndexFilterLimitAlsoAffectType")]
            pub IndexFilterLimitAlsoAffectType = crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType;
            #[cfg(feature = "IndexFilter+IndexFilterRandomType")]
            pub IndexFilterRandomType = crate::GlobalNamespace::IndexFilter_IndexFilterRandomType;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::ValueTuple_3<i32, i32, i32>>>;
            inst fn GetValues() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            ctor fn New_IndexFilter_IndexFilterRandomType_i32_f32_IndexFilter_IndexFilterLimitAlsoAffectType1(start: i32, end: i32, groupSize: i32, random: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType, seed: i32, chunkSize: i32, limit: f32, limitAlsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType);
            ctor fn New_i32_IndexFilter_IndexFilterRandomType_i32_f32_IndexFilter_IndexFilterLimitAlsoAffectType0(start: i32, step: i32, count: i32, groupSize: i32, random: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType, seed: i32, chunkSize: i32, limit: f32, limitAlsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_IndexFilter_IndexFilterRandomType_i32_f32_IndexFilter_IndexFilterLimitAlsoAffectType1(start: i32, end: i32, groupSize: i32, random: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType, seed: i32, chunkSize: i32, limit: f32, limitAlsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType) = ".ctor";
            inst fn _ctor_i32_IndexFilter_IndexFilterRandomType_i32_f32_IndexFilter_IndexFilterLimitAlsoAffectType0(start: i32, step: i32, count: i32, groupSize: i32, random: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType, seed: i32, chunkSize: i32, limit: f32, limitAlsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_VisibleCount() -> i32;
            inst fn get_limitAlsoAffectType() -> crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType;
            inst fn get_limitsDistribution() -> bool;
            inst fn get_limitsDuration() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_IndexFilter+IndexFilterLimitAlsoAffectType")]
cordl_type! {
    #[il2cpp("", "IndexFilter/IndexFilterLimitAlsoAffectType")]
    enum IndexFilter_IndexFilterLimitAlsoAffectType: i32 {
        Distribution = 2i32,
        Duration = 1i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_IndexFilter+IndexFilterRandomType")]
cordl_type! {
    #[il2cpp("", "IndexFilter/IndexFilterRandomType")]
    enum IndexFilter_IndexFilterRandomType: i32 {
        KeepOrder = 1i32,
        NoRandom = 0i32,
        RandomElements = 2i32,
    }
}
