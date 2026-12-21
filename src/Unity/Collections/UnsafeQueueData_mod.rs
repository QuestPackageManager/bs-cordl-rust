use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueData")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueData", feature = "Unity+Collections+UnsafeQueueData")]
    struct UnsafeQueueData {
        fields {
            pub m_FirstBlock: crate::System::IntPtr,
            pub m_LastBlock: crate::System::IntPtr,
            pub m_MaxItems: i32,
            pub m_CurrentRead: i32,
            pub m_CurrentWriteBlockTLS: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            m_BlockSize: i32 = 16384i32;
        }
        methods {
            static fn AllocateQueue<T>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, outBuf: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn AllocateWriteBlockMT<T>(data: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, threadIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn DeallocateQueue(data: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn GetCurrentWriteBlockTLS(threadIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetCurrentWriteBlockTLS(threadIndex: i32, currentWriteBlock: __il::Gc<__il::Il2CppObject>);
        }
    }
}
