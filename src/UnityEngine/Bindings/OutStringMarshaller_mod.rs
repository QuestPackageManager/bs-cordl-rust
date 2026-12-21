use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+OutStringMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "OutStringMarshaller", feature = "UnityEngine+Bindings+OutStringMarshaller")]
    struct OutStringMarshaller, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn GetStringAndDispose(managedSpan: crate::UnityEngine::Bindings::ManagedSpanWrapper) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
