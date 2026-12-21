use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UpdatePackedMaterialDataCacheJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "UpdatePackedMaterialDataCacheJob", feature = "UnityEngine+Rendering+UpdatePackedMaterialDataCacheJob")]
    struct UpdatePackedMaterialDataCacheJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub materialIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub packedMaterialDatas: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub packedMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
        }
        methods {
            inst fn Execute();
            inst fn ProcessMaterial(i: i32);
        }
    }
}
