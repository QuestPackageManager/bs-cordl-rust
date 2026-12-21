use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PrefixSumDrawInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PrefixSumDrawInstancesJob", feature = "UnityEngine+Rendering+PrefixSumDrawInstancesJob")]
    struct PrefixSumDrawInstancesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub rangeHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::RangeKey, i32>,
            pub drawRanges: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub drawBatchIndices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
