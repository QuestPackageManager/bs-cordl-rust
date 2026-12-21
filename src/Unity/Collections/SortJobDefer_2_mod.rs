use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+SortJobDefer_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJobDefer`2", feature = "Unity+Collections+SortJobDefer_2")]
    struct SortJobDefer_2<T, U> {
        fields {
            pub Data: crate::Unity::Collections::NativeList_1<T>,
            pub Comp: U,
        }
        types {
            #[cfg(feature = "Unity+Collections+SortJobDefer_2+SegmentSort")]
            pub SegmentSort = crate::Unity::Collections::SortJobDefer_2_SegmentSort<T, U>;
            #[cfg(feature = "Unity+Collections+SortJobDefer_2+SegmentSortMerge")]
            pub SegmentSortMerge = crate::Unity::Collections::SortJobDefer_2_SegmentSortMerge<T, U>;
        }
        methods {
            inst fn Schedule(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+SortJobDefer_2+SegmentSort")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJobDefer`2/SegmentSort", feature = "Unity+Collections+SortJobDefer_2+SegmentSort")]
    struct SortJobDefer_2_SegmentSort<T, U> {
        implements {
            crate::Unity::Jobs::IJobParallelForDefer,
        }
        fields {
            pub DataRO: crate::Unity::Collections::NativeList_1<T>,
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub Comp: U,
            pub SegmentWidth: i32,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+SortJobDefer_2+SegmentSortMerge")]
cordl_type! {
    #[il2cpp("Unity.Collections", "SortJobDefer`2/SegmentSortMerge", feature = "Unity+Collections+SortJobDefer_2+SegmentSortMerge")]
    struct SortJobDefer_2_SegmentSortMerge<T, U> {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeList_1<T>,
            pub Comp: U,
            pub SegmentWidth: i32,
        }
        methods {
            inst fn Execute();
        }
    }
}
