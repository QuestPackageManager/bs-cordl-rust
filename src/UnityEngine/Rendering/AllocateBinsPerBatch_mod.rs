use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AllocateBinsPerBatch", feature = "UnityEngine+Rendering+AllocateBinsPerBatch")]
    struct AllocateBinsPerBatch {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub binningConfig: crate::UnityEngine::Rendering::BinningConfig,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub drawInstanceIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
            pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererMeshLodSettings: crate::Unity::Collections::NativeArray_1<u8>,
            pub batchBinAllocOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchBinCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub binAllocCounter: crate::Unity::Collections::NativeArray_1<i32>,
            pub binConfigIndices: crate::Unity::Collections::NativeArray_1<i16>,
            pub binVisibleInstanceCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub debugCounterIndexBase: i32,
            pub splitDebugCounters: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute(batchIndex: i32);
            static fn GetPrimitiveCount(indexCount: i32, topology: crate::UnityEngine::MeshTopology, nativeQuads: bool) -> i32;
            inst fn IsInstanceFlipped(rendererIndex: i32) -> bool;
            inst fn IsMeshLodVisible(batchLodLevel: i32, rendererIndex: i32, supportsCrossFade: bool) -> bool;
        }
    }
}
