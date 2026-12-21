use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeListDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeListDispose", feature = "Unity+Collections+NativeListDispose")]
    struct NativeListDispose {
        fields {
            pub m_ListData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
