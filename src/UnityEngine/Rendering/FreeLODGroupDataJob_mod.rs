use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FreeLODGroupDataJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FreeLODGroupDataJob", feature = "UnityEngine+Rendering+FreeLODGroupDataJob")]
    struct FreeLODGroupDataJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub destroyedLODGroupsID: crate::Unity::Collections::NativeArray_1<i32>,
            pub lodGroupsData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
            pub lodGroupDataHash: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub freeLODGroupDataHandles: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub removedRendererCount: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Execute();
        }
    }
}
