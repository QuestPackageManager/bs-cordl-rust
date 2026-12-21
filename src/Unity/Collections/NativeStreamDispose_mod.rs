use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeStreamDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStreamDispose", feature = "Unity+Collections+NativeStreamDispose")]
    struct NativeStreamDispose {
        fields {
            pub m_StreamData: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStream,
        }
        methods {
            inst fn Dispose();
        }
    }
}
