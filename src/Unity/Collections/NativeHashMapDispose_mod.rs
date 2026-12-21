use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeHashMapDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeHashMapDispose", feature = "Unity+Collections+NativeHashMapDispose")]
    struct NativeHashMapDispose {
        fields {
            pub m_HashMapData: __il::Gc<__il::Il2CppObject>,
            pub m_Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
