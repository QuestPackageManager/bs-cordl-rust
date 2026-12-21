use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+ExceptionMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "ExceptionMarshaller", feature = "UnityEngine+Bindings+ExceptionMarshaller")]
    class ExceptionMarshaller: __il::Il2CppObject {
        methods {
            static fn SetPendingException(ex: __il::Gc<crate::System::Exception>);
        }
    }
}
