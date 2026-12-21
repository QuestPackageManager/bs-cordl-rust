use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+StringMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "StringMarshaller", feature = "UnityEngine+Bindings+StringMarshaller")]
    class StringMarshaller: __il::Il2CppObject {
        methods {
            static fn TryMarshalEmptyOrNullString(s: __il::Gc<__il::Il2CppString>, managedSpanWrapper: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
        }
    }
}
