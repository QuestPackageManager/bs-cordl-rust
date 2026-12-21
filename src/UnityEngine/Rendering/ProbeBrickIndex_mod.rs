use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickIndex")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickIndex", feature = "UnityEngine+Rendering+ProbeBrickIndex")]
    class ProbeBrickIndex: __il::Il2CppObject {
        fields {
            pub m_IndexChunks: __il::Gc<crate::System::Collections::BitArray>,
            pub m_IndexChunksCopyForChecks: __il::Gc<crate::System::Collections::BitArray>,
            pub m_ChunksCount: i32,
            pub m_AvailableChunkCount: i32,
            pub m_PhysicalIndexBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_PhysicalIndexBufferData: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_DebugFragmentationBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_DebugFragmentationData: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_NeedUpdateIndexComputeBuffer: bool,
            pub m_UpdateMinIndex: i32,
            pub m_UpdateMaxIndex: i32,
            pub _estimatedVMemCost_k__BackingField: i32,
            pub _fragmentationRate_k__BackingField: f32,
            pub m_CenterRS: crate::UnityEngine::Vector3Int,
        }
        consts {
            kEmptyIndex: i32 = -2i32;
            kFailChunkIndex: i32 = -1i32;
            kIndexChunkSize: i32 = 243i32;
            kMaxSubdivisionLevels: i32 = 7i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeBrickIndex+Brick")]
            pub Brick = crate::UnityEngine::Rendering::ProbeBrickIndex_Brick;
            #[cfg(feature = "UnityEngine+Rendering+ProbeBrickIndex+CellIndexUpdateInfo")]
            pub CellIndexUpdateInfo = crate::UnityEngine::Rendering::ProbeBrickIndex_CellIndexUpdateInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeBrickIndex+IndirectionEntryUpdateInfo")]
            pub IndirectionEntryUpdateInfo = crate::UnityEngine::Rendering::ProbeBrickIndex_IndirectionEntryUpdateInfo;
        }
        methods {
            inst fn AddBricks(cellInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellIndexInfo>, bricks: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>, allocations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, allocationSize: i32, poolWidth: i32, poolHeight: i32);
            static fn BrickOverlapEntry(brickMin: crate::UnityEngine::Vector3Int, brickMax: crate::UnityEngine::Vector3Int, entryMin: crate::UnityEngine::Vector3Int, entryMax: crate::UnityEngine::Vector3Int) -> bool;
            inst fn Cleanup();
            inst fn Clear();
            inst fn ComputeFragmentationRate();
            inst fn FindSlotsForEntries(entriesInfo: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeBrickIndex_IndirectionEntryUpdateInfo>>>) -> bool;
            inst fn GetDebugFragmentationBuffer() -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn GetNumberOfChunks(brickCount: i32) -> i32;
            inst fn GetRemainingChunkCount() -> i32;
            inst fn GetRuntimeResources(rr: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources>);
            static fn LocationToIndex(x: i32, y: i32, z: i32, sizeOfValid: crate::UnityEngine::Vector3Int) -> i32;
            inst fn MarkBrickInPhysicalBuffer(entry: __il::ByRef<crate::UnityEngine::Rendering::ProbeBrickIndex_IndirectionEntryUpdateInfo>, brickMin: crate::UnityEngine::Vector3Int, brickMax: crate::UnityEngine::Vector3Int, brickSubdivLevel: i32, entrySubdivLevel: i32, idx: i32);
            inst fn MergeIndex(index: i32, _cordl_size: i32) -> i32;
            ctor fn New(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget);
            inst fn RemoveBricks(cellInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellIndexInfo>);
            inst fn ReserveChunks(entriesInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeBrickIndex_IndirectionEntryUpdateInfo>>, ignoreErrorLog: bool) -> bool;
            inst fn SizeOfPhysicalIndexFromBudget(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget) -> i32;
            inst fn UpdateDebugData();
            inst fn UploadIndexData();
            inst fn _ctor(memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget) = ".ctor";
            inst fn get_estimatedVMemCost() -> i32;
            inst fn get_fragmentationRate() -> f32;
            inst fn set_estimatedVMemCost(value: i32);
            inst fn set_fragmentationRate(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickIndex+Brick")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickIndex/Brick", feature = "UnityEngine+Rendering+ProbeBrickIndex+Brick")]
    struct ProbeBrickIndex_Brick {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>,
        }
        fields {
            pub position: crate::UnityEngine::Vector3Int,
            pub subdivisionLevel: i32,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Rendering::ProbeBrickIndex_Brick) -> bool;
            inst fn IntersectArea(boundInBricksToCheck: crate::UnityEngine::Bounds) -> bool;
            inst fn _ctor(position: crate::UnityEngine::Vector3Int, subdivisionLevel: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickIndex+CellIndexUpdateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickIndex/CellIndexUpdateInfo", feature = "UnityEngine+Rendering+ProbeBrickIndex+CellIndexUpdateInfo")]
    struct ProbeBrickIndex_CellIndexUpdateInfo {
        fields {
            pub entriesInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeBrickIndex_IndirectionEntryUpdateInfo>>,
        }
        methods {
            inst fn GetNumberOfChunks() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeBrickIndex+IndirectionEntryUpdateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeBrickIndex/IndirectionEntryUpdateInfo", feature = "UnityEngine+Rendering+ProbeBrickIndex+IndirectionEntryUpdateInfo")]
    struct ProbeBrickIndex_IndirectionEntryUpdateInfo {
        fields {
            pub firstChunkIndex: i32,
            pub numberOfChunks: i32,
            pub minSubdivInCell: i32,
            pub minValidBrickIndexForCellAtMaxRes: crate::UnityEngine::Vector3Int,
            pub maxValidBrickIndexForCellAtMaxResPlusOne: crate::UnityEngine::Vector3Int,
            pub entryPositionInBricksAtMaxRes: crate::UnityEngine::Vector3Int,
            pub hasOnlyBiggerBricks: bool,
        }
    }
}
