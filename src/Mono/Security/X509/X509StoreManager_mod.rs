use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509StoreManager")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509StoreManager", feature = "Mono+Security+X509+X509StoreManager")]
    class X509StoreManager: __il::Il2CppObject {
        methods {
            static fn get_CurrentUser() -> __il::Gc<crate::Mono::Security::X509::X509Stores>;
            static fn get_CurrentUserPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_LocalMachine() -> __il::Gc<crate::Mono::Security::X509::X509Stores>;
            static fn get_LocalMachinePath() -> __il::Gc<__il::Il2CppString>;
            static fn get_TrustedRootCertificates() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
        }
    }
}
