use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PropertyNameUtils")]
cordl_type! {
    #[il2cpp("UnityEngine", "PropertyNameUtils", feature = "UnityEngine+PropertyNameUtils")]
    class PropertyNameUtils: __il::Il2CppObject {
        methods {
            static fn PropertyNameFromString(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::PropertyName;
            static fn PropertyNameFromString_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::PropertyName>);
        }
    }
}
