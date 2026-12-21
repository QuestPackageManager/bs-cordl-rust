use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ParallelSortExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelSortExtensions", feature = "UnityEngine+Rendering+ParallelSortExtensions")]
    class ParallelSortExtensions: __il::Il2CppObject {
        consts {
            kMinRadixSortArraySize: i32 = 2048i32;
            kMinRadixSortBatchSize: i32 = 256i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBatchPrefixSumJob")]
            pub RadixSortBatchPrefixSumJob = crate::UnityEngine::Rendering::ParallelSortExtensions_RadixSortBatchPrefixSumJob;
            #[cfg(feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketCountJob")]
            pub RadixSortBucketCountJob = crate::UnityEngine::Rendering::ParallelSortExtensions_RadixSortBucketCountJob;
            #[cfg(feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketSortJob")]
            pub RadixSortBucketSortJob = crate::UnityEngine::Rendering::ParallelSortExtensions_RadixSortBucketSortJob;
            #[cfg(feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortPrefixSumJob")]
            pub RadixSortPrefixSumJob = crate::UnityEngine::Rendering::ParallelSortExtensions_RadixSortPrefixSumJob;
        }
        methods {
            static fn ParallelSort(array: crate::Unity::Collections::NativeArray_1<i32>) -> crate::Unity::Jobs::JobHandle;
            static fn _ParallelSort_g__Swap_2_0(a: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<i32>>, b: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<i32>>) = "<ParallelSort>g__Swap|2_0";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ParallelSortExtensions+RadixSortBatchPrefixSumJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelSortExtensions/RadixSortBatchPrefixSumJob", feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBatchPrefixSumJob")]
    struct ParallelSortExtensions_RadixSortBatchPrefixSumJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub radix: i32,
            pub jobsCount: i32,
            pub array: crate::Unity::Collections::NativeArray_1<i32>,
            pub counter: crate::Unity::Collections::NativeArray_1<i32>,
            pub indicesSum: crate::Unity::Collections::NativeArray_1<i32>,
            pub buckets: crate::Unity::Collections::NativeArray_1<i32>,
            pub indices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            static fn AtomicIncrement(counter: crate::Unity::Collections::NativeArray_1<i32>) -> i32;
            inst fn Execute(index: i32);
            inst fn JobIndexPrefixSum(sum: i32, i: i32) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketCountJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelSortExtensions/RadixSortBucketCountJob", feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketCountJob")]
    struct ParallelSortExtensions_RadixSortBucketCountJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub radix: i32,
            pub jobsCount: i32,
            pub batchSize: i32,
            pub array: crate::Unity::Collections::NativeArray_1<i32>,
            pub buckets: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketSortJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelSortExtensions/RadixSortBucketSortJob", feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortBucketSortJob")]
    struct ParallelSortExtensions_RadixSortBucketSortJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub radix: i32,
            pub batchSize: i32,
            pub array: crate::Unity::Collections::NativeArray_1<i32>,
            pub indices: crate::Unity::Collections::NativeArray_1<i32>,
            pub arraySorted: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ParallelSortExtensions+RadixSortPrefixSumJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelSortExtensions/RadixSortPrefixSumJob", feature = "UnityEngine+Rendering+ParallelSortExtensions+RadixSortPrefixSumJob")]
    struct ParallelSortExtensions_RadixSortPrefixSumJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub jobsCount: i32,
            pub indicesSum: crate::Unity::Collections::NativeArray_1<i32>,
            pub indices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
