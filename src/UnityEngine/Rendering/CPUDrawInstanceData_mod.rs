use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUDrawInstanceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUDrawInstanceData", feature = "UnityEngine+Rendering+CPUDrawInstanceData")]
    class CPUDrawInstanceData: __il::Il2CppObject {
        fields {
            pub m_RangeHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::RangeKey, i32>,
            pub m_DrawRanges: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
            pub m_BatchHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::DrawKey, i32>,
            pub m_DrawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub m_DrawInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
            pub m_DrawInstanceIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub m_DrawBatchIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub m_NeedsRebuild: bool,
        }
        methods {
            inst fn DestroyDrawInstanceIndices(drawInstanceIndicesToDestroy: crate::Unity::Collections::NativeArray_1<i32>);
            inst fn DestroyDrawInstances(destroyedInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn DestroyMaterialDrawInstances(destroyedBatchMaterials: crate::Unity::Collections::NativeArray_1<u32>);
            inst fn Dispose();
            inst fn Initialize();
            inst fn NeedsRebuild();
            ctor fn New();
            inst fn RebuildDrawListsIfNeeded();
            inst fn _ctor() = ".ctor";
            inst fn get_batchHash() -> crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::DrawKey, i32>;
            inst fn get_drawBatchIndices() -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn get_drawBatches() -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>;
            inst fn get_drawInstanceIndices() -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn get_drawInstances() -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>;
            inst fn get_drawRanges() -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>;
            inst fn get_rangeHash() -> crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::RangeKey, i32>;
            inst fn get_valid() -> bool;
        }
    }
}
