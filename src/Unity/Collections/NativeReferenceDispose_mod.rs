use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeReferenceDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeReferenceDispose", feature = "Unity+Collections+NativeReferenceDispose")]
    struct NativeReferenceDispose {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
