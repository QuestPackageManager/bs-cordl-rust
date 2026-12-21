use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RemoveDrawInstanceIndicesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RemoveDrawInstanceIndicesJob", feature = "UnityEngine+Rendering+RemoveDrawInstanceIndicesJob")]
    struct RemoveDrawInstanceIndicesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub drawInstanceIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub drawInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
            pub rangeHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::RangeKey, i32>,
            pub batchHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::DrawKey, i32>,
            pub drawRanges: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
        }
        methods {
            inst fn Execute();
            inst fn RemoveDrawBatch(key: __il::ByRef<crate::UnityEngine::Rendering::DrawKey>);
            inst fn RemoveDrawRange(key: __il::ByRef<crate::UnityEngine::Rendering::RangeKey>);
        }
    }
}
