use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FindNonRegisteredMaterialsJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FindNonRegisteredMaterialsJob", feature = "UnityEngine+Rendering+FindNonRegisteredMaterialsJob")]
    struct FindNonRegisteredMaterialsJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub hashMap: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>,
            pub outInstancesWriter: crate::Unity::Collections::NativeList_1_ParallelWriter<crate::UnityEngine::EntityId>,
            pub outPackedMaterialDatasWriter: crate::Unity::Collections::NativeList_1_ParallelWriter<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
