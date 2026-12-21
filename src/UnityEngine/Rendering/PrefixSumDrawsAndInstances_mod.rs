use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PrefixSumDrawsAndInstances")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PrefixSumDrawsAndInstances", feature = "UnityEngine+Rendering+PrefixSumDrawsAndInstances")]
    struct PrefixSumDrawsAndInstances {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub drawRanges: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
            pub drawBatchIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchBinAllocOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchBinCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub binVisibleInstanceCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchDrawCommandOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub binVisibleInstanceOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub cullingOutput: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchCullingOutputDrawCommands>,
            pub indirectBufferLimits: crate::UnityEngine::Rendering::IndirectBufferLimits,
            pub indirectBufferAllocInfo: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectBufferAllocInfo>,
            pub indirectAllocationCounters: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
