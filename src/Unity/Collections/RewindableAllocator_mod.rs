use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+RewindableAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "RewindableAllocator", feature = "Unity+Collections+RewindableAllocator")]
    struct RewindableAllocator {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::AllocatorManager_IAllocator,
        }
        fields {
            pub m_spinner: crate::Unity::Collections::Spinner,
            pub m_handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub m_block: crate::Unity::Collections::UnmanagedArray_1<crate::Unity::Collections::RewindableAllocator_MemoryBlock>,
            pub m_last: i32,
            pub m_used: i32,
            pub m_enableBlockFree: u8,
            pub m_reachMaxBlockSize: u8,
        }
        consts {
            kBlockBusyAllocateMask: i32 = 2147483647i32;
            kBlockBusyRewindMask: i32 = -2147483648i32;
            kLog2MaxMemoryBlockSize: i32 = 26i32;
            kMaxMemoryBlockSize: i64 = 67108864i64;
            kMaxNumBlocks: i32 = 64i32;
            kMinMemoryBlockSize: i64 = 131072i64;
        }
        types {
            #[cfg(feature = "Unity+Collections+RewindableAllocator+MemoryBlock")]
            pub MemoryBlock = crate::Unity::Collections::RewindableAllocator_MemoryBlock;
            #[cfg(feature = "Unity+Collections+RewindableAllocator+Try_000009F0_BurstDirectCall")]
            pub Try_000009F0_BurstDirectCall = crate::Unity::Collections::RewindableAllocator_Try_000009F0_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+RewindableAllocator+Try_000009F0_PostfixBurstDelegate")]
            pub Try_000009F0_PostfixBurstDelegate = crate::Unity::Collections::RewindableAllocator_Try_000009F0_PostfixBurstDelegate;
            #[cfg(feature = "Unity+Collections+RewindableAllocator+Union")]
            pub Union = crate::Unity::Collections::RewindableAllocator_Union;
        }
        methods {
            inst fn AllocateNativeArray<T>(length: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn AllocateNativeList<T>(capacity: i32) -> crate::Unity::Collections::NativeList_1<T>;
            inst fn Dispose();
            inst fn Initialize(initialSizeInBytes: i32, enableBlockFree: bool);
            inst fn Rewind();
            inst fn TryAllocate(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, startIndex: i32, lastIndex: i32, alignedSize: i64, alignmentMask: i64) -> i32;
            static fn Try_BurstManaged(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try$BurstManaged";
            inst fn Try_ByRefMut0(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            static fn Try_IntPtr_ByRefMut1(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            inst fn get_BlocksAllocated() -> i32;
            inst fn get_BytesAllocated() -> i64;
            inst fn get_EnableBlockFree() -> bool;
            inst fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            inst fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            inst fn get_InitialSizeInBytes() -> i32;
            inst fn get_IsAutoDispose() -> bool;
            inst fn get_IsCustomAllocator() -> bool;
            inst fn get_MaxMemoryBlockSize() -> i64;
            inst fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            inst fn set_EnableBlockFree(value: bool);
            inst fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+RewindableAllocator+MemoryBlock")]
cordl_type! {
    #[il2cpp("Unity.Collections", "RewindableAllocator/MemoryBlock", feature = "Unity+Collections+RewindableAllocator+MemoryBlock")]
    struct RewindableAllocator_MemoryBlock {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_pointer: __il::Gc<__il::Il2CppObject>,
            pub m_bytes: i64,
            pub m_union: crate::Unity::Collections::RewindableAllocator_Union,
        }
        consts {
            kMaximumAlignment: i32 = 16384i32;
        }
        methods {
            inst fn Contains(ptr: crate::System::IntPtr) -> bool;
            inst fn Dispose();
            inst fn Rewind();
            inst fn _ctor(bytes: i64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+RewindableAllocator+Try_000009F0_BurstDirectCall")]
cordl_type! {
    #[il2cpp("Unity.Collections", "RewindableAllocator/Try_000009F0$BurstDirectCall", feature = "Unity+Collections+RewindableAllocator+Try_000009F0_BurstDirectCall")]
    class RewindableAllocator_Try_000009F0_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+RewindableAllocator+Try_000009F0_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "RewindableAllocator/Try_000009F0$PostfixBurstDelegate", feature = "Unity+Collections+RewindableAllocator+Try_000009F0_PostfixBurstDelegate")]
    class RewindableAllocator_Try_000009F0_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, arg2: __il::Gc<crate::System::AsyncCallback>, arg3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+RewindableAllocator+Union")]
cordl_type! {
    #[il2cpp("Unity.Collections", "RewindableAllocator/Union", feature = "Unity+Collections+RewindableAllocator+Union")]
    struct RewindableAllocator_Union {
        fields {
            pub m_long: i64,
        }
        consts {
            allocCountBits: i32 = 24i32;
            allocCountMask: i64 = 16777215i64;
            allocCountOffset: i32 = 40i32;
            currentBits: i32 = 40i32;
            currentMask: i64 = 1099511627775i64;
            currentOffset: i32 = 0i32;
        }
        methods {
            inst fn get_m_allocCount() -> i64;
            inst fn get_m_current() -> i64;
            inst fn set_m_allocCount(value: i64);
            inst fn set_m_current(value: i64);
        }
    }
}
