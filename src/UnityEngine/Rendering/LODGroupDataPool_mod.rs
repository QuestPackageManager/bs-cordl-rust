use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPool", feature = "UnityEngine+Rendering+LODGroupDataPool")]
    class LODGroupDataPool: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_LODGroupData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
            pub m_LODGroupDataHash: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub m_LODGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub m_FreeLODGroupDataHandles: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub m_CrossfadedRendererCount: i32,
            pub m_SupportDitheringCrossFade: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+LODGroupDataPool+LodGroupShaderIDs")]
            pub LodGroupShaderIDs = crate::UnityEngine::Rendering::LODGroupDataPool_LodGroupShaderIDs;
        }
        methods {
            inst fn Dispose();
            inst fn FreeLODGroupData(destroyedLODGroupsID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            ctor fn New(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>, initialInstanceCount: i32, supportDitheringCrossFade: bool);
            inst fn UpdateLODGroupData(inputData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupData>);
            inst fn UpdateLODGroupTransformData(inputData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupData>);
            inst fn _ctor(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>, initialInstanceCount: i32, supportDitheringCrossFade: bool) = ".ctor";
            inst fn get_activeLodGroupCount() -> i32;
            inst fn get_crossfadedRendererCount() -> i32;
            inst fn get_lodGroupCullingData() -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>;
            inst fn get_lodGroupDataHash() -> crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPool+LodGroupShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPool/LodGroupShaderIDs", feature = "UnityEngine+Rendering+LODGroupDataPool+LodGroupShaderIDs")]
    class LODGroupDataPool_LodGroupShaderIDs: __il::Il2CppObject {}
}
