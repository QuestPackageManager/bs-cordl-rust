use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+BuddyAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "BuddyAllocator", feature = "UnityEngine+Rendering+Universal+BuddyAllocator")]
    struct BuddyAllocator {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_ActiveFreeMaskCounts: crate::System::ValueTuple_2<i32, i32>,
            pub m_FreeMasksStorage: crate::System::ValueTuple_2<i32, i32>,
            pub m_FreeMaskIndicesStorage: crate::System::ValueTuple_2<i32, i32>,
            pub m_Allocator: crate::Unity::Collections::Allocator,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+BuddyAllocator+Header")]
            pub Header = crate::UnityEngine::Rendering::Universal::BuddyAllocator_Header;
        }
        methods {
            static fn AlignForward(offset: i32, alignment: i32) -> i32;
            static fn AllocateRange<T>(length: i32, dataSize: __il::ByRefMut<i32>) -> crate::System::ValueTuple_2<i32, i32>;
            inst fn Dispose();
            inst fn Free(allocation: crate::UnityEngine::Rendering::Universal::BuddyAllocation);
            inst fn FreeMaskIndices(level: i32) -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn FreeMasks(level: i32) -> crate::Unity::Collections::NativeArray_1<u64>;
            inst fn GetNativeArray<T>(offset: i32, length: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn LevelLength(level: i32, branchingOrder: i32) -> i32;
            static fn LevelLength64(level: i32, branchingOrder: i32) -> i32;
            static fn LevelOffset(level: i32, branchingOrder: i32) -> i32;
            static fn LevelOffset64(level: i32, branchingOrder: i32) -> i32;
            static fn Pow2(n: i32) -> i32;
            static fn Pow2N(x: i32, n: i32) -> i32;
            static fn PtrAdd(ptr: __il::Gc<__il::Il2CppObject>, bytes: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn TryAllocate(requestedLevel: i32, allocation: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::BuddyAllocation>) -> bool;
            inst fn _ctor(levelCount: i32, branchingOrder: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_freeMaskCounts() -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn get_freeMaskIndicesStorage() -> crate::Unity::Collections::NativeArray_1<i32>;
            inst fn get_freeMasksStorage() -> crate::Unity::Collections::NativeArray_1<u64>;
            inst fn get_header() -> crate::UnityEngine::Rendering::Universal::BuddyAllocator_Header as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::BuddyAllocator_Header>;
            inst fn get_levelCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+BuddyAllocator+Header")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "BuddyAllocator/Header", feature = "UnityEngine+Rendering+Universal+BuddyAllocator+Header")]
    struct BuddyAllocator_Header {
        fields {
            pub branchingOrder: i32,
            pub levelCount: i32,
            pub allocationCount: i32,
            pub freeAllocationIdsCount: i32,
        }
    }
}
