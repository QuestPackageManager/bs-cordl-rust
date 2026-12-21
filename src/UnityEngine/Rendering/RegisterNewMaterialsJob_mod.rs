use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RegisterNewMaterialsJob", feature = "UnityEngine+Rendering+RegisterNewMaterialsJob")]
    struct RegisterNewMaterialsJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub batchIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchMaterialID>,
            pub batchMaterialHashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>,
            pub packedMaterialHashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
