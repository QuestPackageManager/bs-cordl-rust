use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InteropErrorExtensions")]
cordl_type! {
    #[il2cpp("", "InteropErrorExtensions", feature = "InteropErrorExtensions")]
    class InteropErrorExtensions: __il::Il2CppObject {
        methods {
            static fn Info(error: crate::GlobalNamespace::Interop_Error) -> crate::GlobalNamespace::Interop_ErrorInfo;
        }
    }
}
