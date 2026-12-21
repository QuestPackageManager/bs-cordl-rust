use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BuildDrawListsJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BuildDrawListsJob", feature = "UnityEngine+Rendering+BuildDrawListsJob")]
    struct BuildDrawListsJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub batchHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::Rendering::DrawKey, i32>,
            pub drawInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
            pub drawBatches: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
            pub internalDrawIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub drawInstanceIndices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
            k_IntsPerCacheLine: i32 = 16i32;
        }
        methods {
            inst fn Execute(index: i32);
            static fn IncrementCounter(counter: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
