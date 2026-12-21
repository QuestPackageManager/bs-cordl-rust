use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeBitArrayDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeBitArrayDispose", feature = "Unity+Collections+NativeBitArrayDispose")]
    struct NativeBitArrayDispose {
        fields {
            pub m_BitArrayData: __il::Gc<__il::Il2CppObject>,
            pub m_Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
