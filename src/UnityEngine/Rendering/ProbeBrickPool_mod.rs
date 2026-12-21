use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickPool", feature = "UnityEngine+Rendering+ProbeBrickPool")]
    class ProbeBrickPool: __il::Il2CppObject {
        fields {
            pub _estimatedVMemCost_k__BackingField: i32,
            pub m_Pool: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation,
            pub m_NextFreeChunk: crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc,
            pub m_FreeList: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>,
            pub m_AvailableChunkCount: i32,
            pub m_SHBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands,
            pub m_ContainsValidity: bool,
            pub m_ContainsProbeOcclusion: bool,
            pub m_ContainsRenderingLayers: bool,
            pub m_ContainsSkyOcclusion: bool,
            pub m_ContainsSkyShadingDirection: bool,
        }
        consts {
            kBrickCellCount: i32 = 3i32;
            kBrickProbeCountPerDim: i32 = 4i32;
            kBrickProbeCountTotal: i32 = 64i32;
            kChunkProbeCountPerDim: i32 = 512i32;
            kChunkSizeInBricks: i32 = 128i32;
            kMaxPoolWidth: i32 = 2048i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeBrickPool+BrickChunkAlloc")]
            pub BrickChunkAlloc = crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc;
            #[cfg(feature = "UnityEngine+Rendering+ProbeBrickPool+DataLocation")]
            pub DataLocation = crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation;
        }
        methods {
            inst fn Allocate(numberOfBrickChunks: i32, outAllocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, ignoreErrorLog: bool) -> bool;
            inst fn AllocatePool(width: i32, height: i32, depth: i32);
            inst fn Cleanup();
            inst fn Clear();
            static fn CreateDataLocation(numProbes: i32, compressed: bool, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, name: __il::Gc<__il::Il2CppString>, allocateRendertexture: bool, allocateValidityData: bool, allocateRenderingLayers: bool, allocateSkyOcclusionData: bool, allocateSkyShadingDirectionData: bool, allocateProbeOcclusionData: bool, allocatedBytes: __il::ByRefMut<i32>) -> crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation;
            static fn CreateDataTexture(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, name: __il::Gc<__il::Il2CppString>, allocateRendertexture: bool, allocatedBytes: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn Deallocate(allocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>);
            static fn DerivePoolSizeFromBudget(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget, width: __il::ByRefMut<i32>, height: __il::ByRefMut<i32>, depth: __il::ByRefMut<i32>);
            static fn DivRoundUp(x: i32, y: i32) -> i32;
            inst fn EnsureTextureValidity_0() = "EnsureTextureValidity";
            inst fn EnsureTextureValidity__cordl_bool__cordl_bool__cordl_bool__cordl_bool1(renderingLayers: bool, skyOcclusion: bool, skyDirection: bool, probeOcclusion: bool) -> bool = "EnsureTextureValidity";
            static fn EstimateMemoryCost(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> i32;
            static fn EstimateMemoryCostForBlending(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget, compressed: bool, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) -> i32;
            static fn GetChunkCount(brickCount: i32) -> i32;
            static fn GetChunkSizeInBrickCount() -> i32;
            static fn GetChunkSizeInProbeCount() -> i32;
            inst fn GetPoolDimensions() -> crate::UnityEngine::Vector3Int;
            inst fn GetPoolHeight() -> i32;
            inst fn GetPoolWidth() -> i32;
            inst fn GetProbeOcclusionTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn GetRemainingChunkCount() -> i32;
            inst fn GetRuntimeResources(rr: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources>);
            inst fn GetSkyOcclusionTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn GetSkyShadingDirectionIndicesTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn GetValidityTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn Initialize();
            ctor fn New(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, allocateValidityData: bool, allocateRenderingLayerData: bool, allocateSkyOcclusion: bool, allocateSkyShadingData: bool, allocateProbeOcclusionData: bool);
            static fn ProbeCountToDataLocSize(numProbes: i32) -> crate::UnityEngine::Vector3Int;
            inst fn UpdateValidity(source: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation, srcLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, dstLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, destStartIndex: i32);
            inst fn Update_CommandBuffer_ProbeReferenceVolume_CellStreamingScratchBuffer_ProbeReferenceVolume_CellStreamingScratchBufferLayout_List_1__cordl_bool_Texture_ProbeVolumeSHBands__cordl_bool_Texture__cordl_bool_Texture__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dataBuffer: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>, layout: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout, dstLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, updateSharedData: bool, validityTexture: __il::Gc<crate::UnityEngine::Texture>, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, skyOcclusion: bool, skyOcclusionTexture: __il::Gc<crate::UnityEngine::Texture>, skyShadingDirections: bool, skyShadingDirectionsTexture: __il::Gc<crate::UnityEngine::Texture>, probeOcclusion: bool) = "Update";
            inst fn Update_ProbeBrickPool_DataLocation_List_1_List_1_i32_ProbeVolumeSHBands0(source: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation, srcLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, dstLocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, destStartIndex: i32, bands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) = "Update";
            inst fn _ctor(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands, allocateValidityData: bool, allocateRenderingLayerData: bool, allocateSkyOcclusion: bool, allocateSkyShadingData: bool, allocateProbeOcclusionData: bool) = ".ctor";
            inst fn get_estimatedVMemCost() -> i32;
            inst fn set_estimatedVMemCost(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickPool+BrickChunkAlloc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickPool/BrickChunkAlloc", feature = "UnityEngine+Rendering+ProbeBrickPool+BrickChunkAlloc")]
    struct ProbeBrickPool_BrickChunkAlloc {
        fields {
            pub x: i32,
            pub y: i32,
            pub z: i32,
        }
        methods {
            inst fn flattenIndex(sx: i32, sy: i32) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickPool+DataLocation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickPool/DataLocation", feature = "UnityEngine+Rendering+ProbeBrickPool+DataLocation")]
    struct ProbeBrickPool_DataLocation {
        fields {
            pub TexL0_L1rx: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL1_G_ry: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL1_B_rz: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL2_0: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL2_1: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL2_2: __il::Gc<crate::UnityEngine::Texture>,
            pub TexL2_3: __il::Gc<crate::UnityEngine::Texture>,
            pub TexProbeOcclusion: __il::Gc<crate::UnityEngine::Texture>,
            pub TexValidity: __il::Gc<crate::UnityEngine::Texture>,
            pub TexSkyOcclusion: __il::Gc<crate::UnityEngine::Texture>,
            pub TexSkyShadingDirectionIndices: __il::Gc<crate::UnityEngine::Texture>,
            pub width: i32,
            pub height: i32,
            pub depth: i32,
        }
        methods {
            inst fn Cleanup();
        }
    }
}
