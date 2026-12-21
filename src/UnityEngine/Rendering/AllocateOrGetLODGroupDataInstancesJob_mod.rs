use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateOrGetLODGroupDataInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AllocateOrGetLODGroupDataInstancesJob", feature = "UnityEngine+Rendering+AllocateOrGetLODGroupDataInstancesJob")]
    struct AllocateOrGetLODGroupDataInstancesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub lodGroupsID: crate::Unity::Collections::NativeArray_1<i32>,
            pub lodGroupsData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
            pub lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub lodGroupDataHash: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub freeLODGroupDataHandles: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub lodGroupInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub previousRendererCount: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Execute();
        }
    }
}
