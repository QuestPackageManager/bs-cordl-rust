use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUSharedInstanceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUSharedInstanceData", feature = "UnityEngine+Rendering+CPUSharedInstanceData")]
    struct CPUSharedInstanceData {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_StructData: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_InstanceIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SharedInstanceHandle>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub materialIDArrays: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SmallEntityIdArray>,
            pub meshIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub localAABBs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::AABB>,
            pub flags: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::CPUSharedInstanceFlags>,
            pub lodGroupAndMasks: crate::Unity::Collections::NativeArray_1<u32>,
            pub meshLodInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenMeshLodInfo>,
            pub gameObjectLayers: crate::Unity::Collections::NativeArray_1<i32>,
            pub refCounts: crate::Unity::Collections::NativeArray_1<i32>,
        }
        consts {
            k_InvalidIndex: i32 = -1i32;
            k_InvalidLODGroupAndMask: u32 = 4294967295u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CPUSharedInstanceData+ReadOnly")]
            pub ReadOnly = crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly;
        }
        methods {
            inst fn Add(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn AddNoGrow(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn AddUnsafe(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn AsReadOnly() -> crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly;
            inst fn Dispose();
            inst fn EnsureFreeInstances(instancesCount: i32);
            inst fn GetFreeInstancesCount() -> i32;
            inst fn Get_Flags(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> crate::UnityEngine::Rendering::CPUSharedInstanceFlags;
            inst fn Get_GameObjectLayer(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn Get_LODGroupAndMask(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> u32;
            inst fn Get_LocalAABB(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> crate::UnityEngine::Rendering::AABB as __il::ByRefMut<crate::UnityEngine::Rendering::AABB>;
            inst fn Get_MaterialIDs(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> crate::UnityEngine::Rendering::SmallEntityIdArray as __il::ByRefMut<crate::UnityEngine::Rendering::SmallEntityIdArray>;
            inst fn Get_MeshID(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn Get_RefCount(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn Get_RendererGroupID(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn Grow(newCapacity: i32);
            inst fn IndexToSharedInstance(index: i32) -> crate::UnityEngine::Rendering::SharedInstanceHandle;
            inst fn Initialize(initCapacity: i32);
            inst fn InstanceToIndex(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData>, instance: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            inst fn IsFreeInstanceHandle(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> bool;
            inst fn IsValidIndex(index: i32) -> bool;
            inst fn IsValidInstance(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> bool;
            inst fn Remove(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn Set(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, rendererGroupID: crate::UnityEngine::EntityId, materialIDs: __il::ByRef<crate::UnityEngine::Rendering::SmallEntityIdArray>, meshID: i32, localAABB: __il::ByRef<crate::UnityEngine::Rendering::AABB>, transformUpdateFlags: crate::UnityEngine::Rendering::TransformUpdateFlags, instanceFlags: crate::UnityEngine::Rendering::InstanceFlags, lodGroupAndMask: u32, meshLodInfo: crate::UnityEngine::Rendering::GPUDrivenMeshLodInfo, gameObjectLayer: i32, refCount: i32);
            inst fn SetDefault(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn Set_Flags(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, instanceFlags: crate::UnityEngine::Rendering::CPUSharedInstanceFlags);
            inst fn Set_GameObjectLayer(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, gameObjectLayer: i32);
            inst fn Set_LODGroupAndMask(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, lodGroupAndMask: u32);
            inst fn Set_LocalAABB(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, localAABB: __il::ByRef<crate::UnityEngine::Rendering::AABB>);
            inst fn Set_MaterialIDs(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, materialIDs: __il::ByRef<crate::UnityEngine::Rendering::SmallEntityIdArray>);
            inst fn Set_MeshID(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, meshID: i32);
            inst fn Set_RefCount(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, refCount: i32);
            inst fn Set_RendererGroupID(instance: crate::UnityEngine::Rendering::SharedInstanceHandle, rendererGroupID: i32);
            inst fn SharedInstanceToIndex(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn get_handlesLength() -> i32;
            inst fn get_instancesCapacity() -> i32;
            inst fn get_instancesLength() -> i32;
            inst fn set_instancesCapacity(value: i32);
            inst fn set_instancesLength(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUSharedInstanceData+ReadOnly")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUSharedInstanceData/ReadOnly", feature = "UnityEngine+Rendering+CPUSharedInstanceData+ReadOnly")]
    struct CPUSharedInstanceData_ReadOnly {
        fields {
            pub instanceIndices: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SharedInstanceHandle>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub materialIDArrays: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>,
            pub meshIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub localAABBs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::AABB>,
            pub flags: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::CPUSharedInstanceFlags>,
            pub lodGroupAndMasks: crate::Unity::Collections::NativeArray_1_ReadOnly<u32>,
            pub meshLodInfos: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::GPUDrivenMeshLodInfo>,
            pub gameObjectLayers: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub refCounts: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
        }
        methods {
            inst fn IndexToSharedInstance(index: i32) -> crate::UnityEngine::Rendering::SharedInstanceHandle;
            inst fn InstanceToIndex(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly>, instance: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            inst fn IsValidIndex(index: i32) -> bool;
            inst fn IsValidSharedInstance(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> bool;
            inst fn SharedInstanceToIndex(instance: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn _ctor(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUSharedInstanceData>) = ".ctor";
            inst fn get_handlesLength() -> i32;
            inst fn get_instancesLength() -> i32;
        }
    }
}
