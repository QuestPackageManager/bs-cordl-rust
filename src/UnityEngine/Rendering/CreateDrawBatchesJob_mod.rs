use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CreateDrawBatchesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CreateDrawBatchesJob", feature = "UnityEngine+Rendering+CreateDrawBatchesJob")]
    struct CreateDrawBatchesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub implicitInstanceIndices: bool,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub rendererData: crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
            pub batchMeshHash: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<i32, crate::UnityEngine::Rendering::BatchMeshID>,
            pub batchMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<i32, crate::UnityEngine::Rendering::BatchMaterialID>,
            pub packedMaterialDataHash: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<i32, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub rangeHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::RangeKey, i32>,
            pub drawRanges: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
            pub batchHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::DrawKey, i32>,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub drawInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
        }
        methods {
            inst fn EditDrawBatch(key: __il::ByRef<crate::UnityEngine::Rendering::DrawKey>, subMeshDescriptor: __il::ByRef<crate::UnityEngine::Rendering::SubMeshDescriptor>) -> __il::ByRefMut<crate::UnityEngine::Rendering::DrawBatch>;
            inst fn EditDrawRange(key: __il::ByRef<crate::UnityEngine::Rendering::RangeKey>) -> __il::ByRefMut<crate::UnityEngine::Rendering::DrawRange>;
            inst fn Execute();
            inst fn ProcessRenderer(i: i32);
        }
    }
}
