use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeGlobalIndirection")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeGlobalIndirection", feature = "UnityEngine+Rendering+ProbeGlobalIndirection")]
    class ProbeGlobalIndirection: __il::Il2CppObject {
        fields {
            pub _estimatedVMemCost_k__BackingField: i32,
            pub m_IndexOfIndicesBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_IndexOfIndicesData: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_CellSizeInMinBricks: i32,
            pub m_EntriesCount: crate::UnityEngine::Vector3Int,
            pub m_EntryMin: crate::UnityEngine::Vector3Int,
            pub m_EntryMax: crate::UnityEngine::Vector3Int,
            pub m_NeedUpdateComputeBuffer: bool,
        }
        consts {
            kEntryMaxSubdivLevel: i32 = 3i32;
            kUintPerEntry: i32 = 3i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeGlobalIndirection+IndexMetaData")]
            pub IndexMetaData = crate::UnityEngine::Rendering::ProbeGlobalIndirection_IndexMetaData;
        }
        methods {
            inst fn Cleanup();
            inst fn GetFlatIdxForEntry(entryPosition: crate::UnityEngine::Vector3Int) -> i32;
            inst fn GetFlatIndex(normalizedPos: crate::UnityEngine::Vector3Int) -> i32;
            inst fn GetFlatIndicesForCell(cellPosition: crate::UnityEngine::Vector3Int) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetGlobalIndirectionDimension() -> crate::UnityEngine::Vector3Int;
            inst fn GetGlobalIndirectionMinEntry() -> crate::UnityEngine::Vector3Int;
            inst fn GetMinMaxEntry(minEntry: __il::ByRefMut<crate::UnityEngine::Vector3Int>, maxEntry: __il::ByRefMut<crate::UnityEngine::Vector3Int>);
            inst fn GetRuntimeResources(rr: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources>);
            inst fn MarkEntriesAsUnloaded(entriesFlatIndices: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New(cellMin: crate::UnityEngine::Vector3Int, cellMax: crate::UnityEngine::Vector3Int, cellSizeInMinBricks: i32);
            inst fn PushComputeData();
            inst fn UpdateCell(cellInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellIndexInfo>);
            inst fn _ctor(cellMin: crate::UnityEngine::Vector3Int, cellMax: crate::UnityEngine::Vector3Int, cellSizeInMinBricks: i32) = ".ctor";
            inst fn get_entriesPerCellDimension() -> i32;
            inst fn get_entrySizeInBricks() -> i32;
            inst fn get_estimatedVMemCost() -> i32;
            inst fn set_estimatedVMemCost(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeGlobalIndirection+IndexMetaData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeGlobalIndirection/IndexMetaData", feature = "UnityEngine+Rendering+ProbeGlobalIndirection+IndexMetaData")]
    struct ProbeGlobalIndirection_IndexMetaData {
        fields {
            pub minLocalIdx: crate::UnityEngine::Vector3Int,
            pub maxLocalIdxPlusOne: crate::UnityEngine::Vector3Int,
            pub firstChunkIndex: i32,
            pub minSubdiv: i32,
        }
        methods {
            inst fn Pack(vals: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>);
        }
    }
}
