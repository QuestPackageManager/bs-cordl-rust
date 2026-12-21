use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawCommandOutputPerBatch")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawCommandOutputPerBatch", feature = "UnityEngine+Rendering+DrawCommandOutputPerBatch")]
    struct DrawCommandOutputPerBatch {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub binningConfig: crate::UnityEngine::Rendering::BinningConfig,
            pub batchIDs: crate::Unity::Collections::NativeParallelHashMap_2<u32, crate::UnityEngine::Rendering::BatchID>,
            pub instanceDataBuffer: crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ReadOnly,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub drawInstanceIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
            pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererMeshLodSettings: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererCrossFadeValues: crate::Unity::Collections::NativeArray_1<u8>,
            pub batchBinAllocOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchBinCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchDrawCommandOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub binConfigIndices: crate::Unity::Collections::NativeArray_1<i16>,
            pub binVisibleInstanceOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub binVisibleInstanceCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub cullingOutput: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchCullingOutputDrawCommands>,
            pub indirectBufferLimits: crate::UnityEngine::Rendering::IndirectBufferLimits,
            pub visibleInstancesBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub indirectArgsBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub indirectBufferAllocInfo: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectBufferAllocInfo>,
            pub indirectDrawInfoGlobalArray: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectDrawInfo>,
            pub indirectInstanceInfoGlobalArray: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::IndirectInstanceInfo>,
        }
        methods {
            inst fn EncodeGPUInstanceIndexAndCrossFade(rendererIndex: i32, negateCrossFade: bool) -> i32;
            inst fn Execute(batchIndex: i32);
            inst fn IsInstanceFlipped(rendererIndex: i32) -> bool;
            inst fn IsMeshLodVisible(batchLodLevel: i32, rendererIndex: i32, supportsCrossFade: bool, negateCrossfade: __il::ByRefMut<bool>) -> bool;
        }
    }
}
