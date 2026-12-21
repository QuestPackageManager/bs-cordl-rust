use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueBlockPoolData")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueBlockPoolData", feature = "Unity+Collections+UnsafeQueueBlockPoolData")]
    struct UnsafeQueueBlockPoolData {
        fields {
            pub m_FirstBlock: crate::System::IntPtr,
            pub m_NumBlocks: i32,
            pub m_MaxBlocks: i32,
            pub m_AllocLock: i32,
        }
        consts {
            m_BlockSize: i32 = 16384i32;
        }
        methods {
            inst fn AllocateBlock() -> __il::Gc<__il::Il2CppObject>;
            inst fn FreeBlock(block: __il::Gc<__il::Il2CppObject>);
        }
    }
}
