use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+SortJob_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJob`2", feature = "Unity+Collections+SortJob_2")]
    struct SortJob_2<T, U> {
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub Comp: U,
            pub Length: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+SortJob_2+SegmentSort")]
            pub SegmentSort = crate::Unity::Collections::SortJob_2_SegmentSort<T, U>;
            #[cfg(feature = "Unity+Collections+SortJob_2+SegmentSortMerge")]
            pub SegmentSortMerge = crate::Unity::Collections::SortJob_2_SegmentSortMerge<T, U>;
        }
        methods {
            inst fn Schedule(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+SortJob_2+SegmentSort")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJob`2/SegmentSort", feature = "Unity+Collections+SortJob_2+SegmentSort")]
    struct SortJob_2_SegmentSort<T, U> {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub Comp: U,
            pub Length: i32,
            pub SegmentWidth: i32,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+SortJob_2+SegmentSortMerge")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJob`2/SegmentSortMerge", feature = "Unity+Collections+SortJob_2+SegmentSortMerge")]
    struct SortJob_2_SegmentSortMerge<T, U> {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub Comp: U,
            pub Length: i32,
            pub SegmentWidth: i32,
        }
        methods {
            inst fn Execute();
        }
    }
}
