use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ArrayOfArrays_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ArrayOfArrays`1", feature = "Unity+Collections+ArrayOfArrays_1")]
    struct ArrayOfArrays_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_backingAllocatorHandle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub m_lengthInElements: i32,
            pub m_capacityInElements: i32,
            pub m_log2BlockSizeInElements: i32,
            pub m_blocks: i32,
            pub m_block: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn BlockIndexOfElement(elementIndex: i32) -> i32;
            inst fn CheckBlockIndex(blockIndex: i32);
            inst fn CheckBlockIsNotNull(blockIndex: i32);
            inst fn CheckElementIndex(elementIndex: i32);
            inst fn Clear();
            inst fn Dispose();
            inst fn LockfreeAdd(t: T);
            inst fn RemoveAtSwapBack(elementIndex: i32);
            inst fn Rewind();
            inst fn TrimExcess();
            inst fn _ctor(capacityInElements: i32, backingAllocatorHandle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, log2BlockSizeInElements: i32) = ".ctor";
            inst fn get_BlockMask() -> i32;
            inst fn get_BlockSizeInBytes() -> i32;
            inst fn get_BlockSizeInElements() -> i32;
            inst fn get_Capacity() -> i32;
            inst fn get_Item(elementIndex: i32) -> T as __il::ByRefMut<T>;
            inst fn get_Length() -> i32;
        }
    }
}
