use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeArrayDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArrayDispose", feature = "Unity+Collections+NativeArrayDispose")]
    struct NativeArrayDispose {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::Allocator,
        }
        methods {
            inst fn Dispose();
        }
    }
}
