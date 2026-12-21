use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BlockAllocator", feature = "UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator")]
    struct BlockAllocator {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_FreeElementCount: i32,
            pub m_MaxElementCount: i32,
            pub m_freeBlocks: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Block>,
            pub m_usedBlocks: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Block>,
            pub m_freeSlots: crate::Unity::Collections::NativeList_1<i32>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Allocation")]
            pub Allocation = crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Block")]
            pub Block = crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Block;
        }
        methods {
            inst fn Allocate(elementCounts: i32) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation;
            inst fn CalculateGeometricGrowthCapacity(desiredNewCapacity: i32, maxAllowedNewCapacity: i32) -> i32;
            inst fn Dispose();
            inst fn FreeAllocation(allocation: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>);
            inst fn GetExpectedGrowthToFitAllocation(elementCounts: i32, maxAllowedCapacity: i32, newCapacity: __il::ByRefMut<i32>) -> bool;
            inst fn Grow(newDesiredCapacity: i32, maxAllowedCapacity: i32) -> i32;
            inst fn GrowAndAllocate_ByRefMut0(elementCounts: i32, oldCapacity: __il::ByRefMut<i32>, newCapacity: __il::ByRefMut<i32>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation = "GrowAndAllocate";
            inst fn GrowAndAllocate_i32_ByRefMut1(elementCounts: i32, maxAllowedCapacity: i32, oldCapacity: __il::ByRefMut<i32>, newCapacity: __il::ByRefMut<i32>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation = "GrowAndAllocate";
            inst fn Initialize(maxElementCounts: i32);
            inst fn MergeBlockFrontBack(freeBlockId: i32) -> i32;
            inst fn SplitAllocation(allocation: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>, count: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>>;
            inst fn get_allocatedSize() -> i32;
            inst fn get_capacity() -> i32;
            inst fn get_freeBlocks() -> i32;
            inst fn get_freeElementsCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Allocation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BlockAllocator/Allocation", feature = "UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Allocation")]
    struct BlockAllocator_Allocation {
        fields {
            pub handle: i32,
            pub block: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Block,
        }
        methods {
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Block")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BlockAllocator/Block", feature = "UnityEngine+Rendering+UnifiedRayTracing+BlockAllocator+Block")]
    struct BlockAllocator_Block {
        fields {
            pub offset: i32,
            pub count: i32,
        }
    }
}
