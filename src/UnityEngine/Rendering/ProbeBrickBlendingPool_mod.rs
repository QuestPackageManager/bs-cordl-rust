use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickBlendingPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickBlendingPool", feature = "UnityEngine+Rendering+ProbeBrickBlendingPool")]
    class ProbeBrickBlendingPool: __il::Il2CppObject {
        fields {
            pub m_ChunkList: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_MappedChunks: i32,
            pub m_State0: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickPool>,
            pub m_State1: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickPool>,
            pub m_MemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget,
            pub m_ShBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands,
            pub m_ProbeOcclusion: bool,
        }
        methods {
            inst fn Allocate(numberOfBrickChunks: i32, outAllocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>) -> bool;
            inst fn AllocateResourcesIfNeeded();
            inst fn BlendChunks(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, dstPool: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickPool>);
            inst fn Cleanup();
            inst fn Clear();
            inst fn Deallocate(allocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>);
            inst fn EnsureTextureValidity();
            inst fn GetPoolDepth() -> i32;
            inst fn GetPoolHeight() -> i32;
            inst fn GetPoolWidth() -> i32;
            static fn Initialize();
            ctor fn New(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, probeOcclusion: bool);
            inst fn PerformBlending(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, factor: f32, dstPool: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickPool>);
            inst fn Update_CommandBuffer_ProbeReferenceVolume_CellStreamingScratchBuffer_ProbeReferenceVolume_CellStreamingScratchBufferLayout_List_1_Texture__cordl_bool_Texture__cordl_bool_Texture__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dataBuffer: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>, layout: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout, dstLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, state: i32, validityTexture: __il::Gc<crate::UnityEngine::Texture>, skyOcclusion: bool, skyOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>, skyShadingDirections: bool, skyShadingDirectionsTexture: __il::Gc<crate::UnityEngine::Texture>, probeOcclusion: bool) = "Update";
            inst fn Update_ProbeBrickPool_DataLocation_List_1_List_1_i32_0(source: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation, srcLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, dstLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, destStartIndex: i32, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, state: i32) = "Update";
            inst fn _ctor(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, probeOcclusion: bool) = ".ctor";
            inst fn get_estimatedVMemCost() -> i32;
            inst fn get_isAllocated() -> bool;
        }
    }
}
