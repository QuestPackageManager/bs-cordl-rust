use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+Debug")]
cordl_type! {
    #[il2cpp("Mono.Unity", "Debug", feature = "Mono+Unity+Debug")]
    class Debug: __il::Il2CppObject {
        methods {
            static fn CheckAndThrow_Il2CppString_AlertDescription0(errorState: crate::Mono::Unity::UnityTls_unitytls_errorstate, context: __il::Gc<__il::Il2CppString>, defaultAlert: crate::Mono::Security::Interface::AlertDescription) = "CheckAndThrow";
            static fn CheckAndThrow_UnityTls_unitytls_x509verify_result_Il2CppString_AlertDescription1(errorState: crate::Mono::Unity::UnityTls_unitytls_errorstate, verifyResult: crate::Mono::Unity::UnityTls_unitytls_x509verify_result, context: __il::Gc<__il::Il2CppString>, defaultAlert: crate::Mono::Security::Interface::AlertDescription) = "CheckAndThrow";
        }
    }
}
