use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeScratchBufferPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeScratchBufferPool", feature = "UnityEngine+Rendering+ProbeVolumeScratchBufferPool")]
    class ProbeVolumeScratchBufferPool: __il::Il2CppObject {
        fields {
            pub _chunkSize_k__BackingField: i32,
            pub _maxChunkCount_k__BackingField: i32,
            pub m_L0Size: i32,
            pub m_L1Size: i32,
            pub m_ValiditySize: i32,
            pub m_ValidityLayerCount: i32,
            pub m_L2Size: i32,
            pub m_ProbeOcclusionSize: i32,
            pub m_SkyOcclusionSize: i32,
            pub m_SkyShadingDirectionSize: i32,
            pub m_CurrentlyAllocatedChunkCount: i32,
            pub m_Pools: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumeScratchBufferPool_ScratchBufferPool>>>,
            pub m_Layouts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeScratchBufferPool+ScratchBufferPool")]
            pub ScratchBufferPool = crate::UnityEngine::Rendering::ProbeVolumeScratchBufferPool_ScratchBufferPool;
        }
        methods {
            inst fn AllocateScratchBuffer(chunkCount: i32, scratchBuffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>>, layout: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout>, allocateGraphicsBuffers: bool) -> bool;
            inst fn Cleanup();
            inst fn CreateScratchBuffer(chunkCount: i32, allocateGraphicsBuffers: bool) -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>;
            inst fn GetOrCreateScratchBufferLayout(chunkCount: i32) -> crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout;
            ctor fn New(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands);
            inst fn ReleaseScratchBuffer(scratchBuffer: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>);
            inst fn _ctor(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>, shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) = ".ctor";
            inst fn get_allocatedMemory() -> i32;
            inst fn get_chunkSize() -> i32;
            inst fn get_maxChunkCount() -> i32;
            inst fn set_chunkSize(value: i32);
            inst fn set_maxChunkCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeScratchBufferPool+ScratchBufferPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeScratchBufferPool/ScratchBufferPool", feature = "UnityEngine+Rendering+ProbeVolumeScratchBufferPool+ScratchBufferPool")]
    class ProbeVolumeScratchBufferPool_ScratchBufferPool: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumeScratchBufferPool_ScratchBufferPool>>,
        }
        fields {
            pub chunkCount: i32,
            pub pool: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>>>,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeScratchBufferPool_ScratchBufferPool>) -> i32;
            ctor fn New_1();
            ctor fn New_i32_0(chunkCount: i32);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_i32_0(chunkCount: i32) = ".ctor";
        }
    }
}
