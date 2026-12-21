use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnsafeQueueBlockHeader")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnsafeQueueBlockHeader", feature = "Unity+Collections+UnsafeQueueBlockHeader")]
    struct UnsafeQueueBlockHeader {
        fields {
            pub m_NextBlock: __il::Gc<__il::Il2CppObject>,
            pub m_NumItems: i32,
        }
    }
}
