use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeTextDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeTextDispose", feature = "Unity+Collections+NativeTextDispose")]
    struct NativeTextDispose {
        fields {
            pub m_TextData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
