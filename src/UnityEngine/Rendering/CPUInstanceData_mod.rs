use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUInstanceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUInstanceData", feature = "UnityEngine+Rendering+CPUInstanceData")]
    struct CPUInstanceData {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_StructData: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_InstanceIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub sharedInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SharedInstanceHandle>,
            pub localToWorldIsFlippedBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub worldAABBs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::AABB>,
            pub tetrahedronCacheIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub movedInCurrentFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub movedInPreviousFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub visibleInPreviousFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub editorData: crate::UnityEngine::Rendering::EditorInstanceDataArrays,
            pub meshLodData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData>,
        }
        consts {
            k_InvalidIndex: i32 = -1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CPUInstanceData+ReadOnly")]
            pub ReadOnly = crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly;
        }
        methods {
            inst fn Add(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn AddNoGrow(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn AddUnsafe(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn AsReadOnly() -> crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly;
            inst fn Dispose();
            inst fn EnsureFreeInstances(instancesCount: i32);
            inst fn GetFreeInstancesCount() -> i32;
            inst fn Get_LocalToWorldIsFlipped(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn Get_MeshLodData(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData;
            inst fn Get_MovedInCurrentFrame(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn Get_MovedInPreviousFrame(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn Get_SharedInstance(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::SharedInstanceHandle;
            inst fn Get_TetrahedronCacheIndex(instance: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            inst fn Get_VisibleInPreviousFrame(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn Get_WorldAABB(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::AABB;
            inst fn Get_WorldBounds(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::AABB as __il::ByRefMut<crate::UnityEngine::Rendering::AABB>;
            inst fn Grow(newCapacity: i32);
            inst fn IndexToInstance(index: i32) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn Initialize(initCapacity: i32);
            inst fn InstanceToIndex(instance: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            inst fn IsFreeInstanceHandle(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn IsValidIndex(index: i32) -> bool;
            inst fn IsValidInstance(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn Remove(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn Set(instance: crate::UnityEngine::Rendering::InstanceHandle, sharedInstance: crate::UnityEngine::Rendering::SharedInstanceHandle, localToWorldIsFlipped: bool, worldAABB: __il::ByRef<crate::UnityEngine::Rendering::AABB>, tetrahedronCacheIndex: i32, movedInCurrentFrame: bool, movedInPreviousFrame: bool, visibleInPreviousFrame: bool, meshLod: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData>);
            inst fn SetDefault(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn Set_LocalToWorldIsFlipped(instance: crate::UnityEngine::Rendering::InstanceHandle, isFlipped: bool);
            inst fn Set_MeshLodData(instance: crate::UnityEngine::Rendering::InstanceHandle, meshLod: crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData);
            inst fn Set_MovedInCurrentFrame(instance: crate::UnityEngine::Rendering::InstanceHandle, movedInCurrentFrame: bool);
            inst fn Set_MovedInPreviousFrame(instance: crate::UnityEngine::Rendering::InstanceHandle, movedInPreviousFrame: bool);
            inst fn Set_SharedInstance(instance: crate::UnityEngine::Rendering::InstanceHandle, sharedInstance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn Set_TetrahedronCacheIndex(instance: crate::UnityEngine::Rendering::InstanceHandle, tetrahedronCacheIndex: i32);
            inst fn Set_VisibleInPreviousFrame(instance: crate::UnityEngine::Rendering::InstanceHandle, visibleInPreviousFrame: bool);
            inst fn Set_WorldAABB(instance: crate::UnityEngine::Rendering::InstanceHandle, worldBounds: __il::ByRef<crate::UnityEngine::Rendering::AABB>);
            inst fn get_handlesLength() -> i32;
            inst fn get_instancesCapacity() -> i32;
            inst fn get_instancesLength() -> i32;
            inst fn set_instancesCapacity(value: i32);
            inst fn set_instancesLength(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUInstanceData+ReadOnly")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUInstanceData/ReadOnly", feature = "UnityEngine+Rendering+CPUInstanceData+ReadOnly")]
    struct CPUInstanceData_ReadOnly {
        fields {
            pub instanceIndices: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>,
            pub sharedInstances: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SharedInstanceHandle>,
            pub localToWorldIsFlippedBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub worldAABBs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::AABB>,
            pub tetrahedronCacheIndices: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub movedInCurrentFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub movedInPreviousFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub visibleInPreviousFrameBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub editorData: crate::UnityEngine::Rendering::EditorInstanceDataArrays_ReadOnly,
            pub meshLodData: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData>,
        }
        methods {
            inst fn IndexToInstance(index: i32) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn InstanceToIndex(instance: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            inst fn IsValidIndex(index: i32) -> bool;
            inst fn IsValidInstance(instance: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            inst fn _ctor(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData>) = ".ctor";
            inst fn get_handlesLength() -> i32;
            inst fn get_instancesLength() -> i32;
        }
    }
}
