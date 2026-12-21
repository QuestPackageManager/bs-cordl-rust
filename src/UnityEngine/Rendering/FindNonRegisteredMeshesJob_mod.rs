use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FindNonRegisteredMeshesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FindNonRegisteredMeshesJob", feature = "UnityEngine+Rendering+FindNonRegisteredMeshesJob")]
    struct FindNonRegisteredMeshesJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub hashMap: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMeshID>,
            pub outInstancesWriter: crate::Unity::Collections::NativeList_1_ParallelWriter<crate::UnityEngine::EntityId>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
