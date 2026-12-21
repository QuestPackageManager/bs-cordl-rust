use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMeshesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RegisterNewMeshesJob", feature = "UnityEngine+Rendering+RegisterNewMeshesJob")]
    struct RegisterNewMeshesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub batchIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchMeshID>,
            pub hashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMeshID>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
