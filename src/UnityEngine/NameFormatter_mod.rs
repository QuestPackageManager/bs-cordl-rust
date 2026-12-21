use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+NameFormatter")]
cordl_type! {
    #[il2cpp("UnityEngine", "NameFormatter", feature = "UnityEngine+NameFormatter")]
    class NameFormatter: __il::Il2CppObject {
        methods {
            static fn FormatVariableName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatVariableName_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
