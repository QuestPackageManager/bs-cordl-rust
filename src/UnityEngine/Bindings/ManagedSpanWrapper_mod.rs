use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+ManagedSpanWrapper")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "ManagedSpanWrapper", feature = "UnityEngine+Bindings+ManagedSpanWrapper")]
    struct ManagedSpanWrapper {
        fields {
            pub begin: __il::Gc<__il::Il2CppObject>,
            pub length: i32,
        }
        methods {
            static fn ToReadOnlySpan<T>(spanWrapper: crate::UnityEngine::Bindings::ManagedSpanWrapper) -> crate::System::ReadOnlySpan_1<T>;
            inst fn _ctor(begin: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
        }
    }
}
