use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+CertHelper")]
cordl_type! {
    #[il2cpp("Mono.Unity", "CertHelper", feature = "Mono+Unity+CertHelper")]
    class CertHelper: __il::Il2CppObject {
        methods {
            static fn AddCertificateToNativeChain(nativeCertificateChain: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, errorState: __il::Gc<__il::Il2CppObject>);
            static fn AddCertificatesToNativeChain(nativeCertificateChain: __il::Gc<__il::Il2CppObject>, certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, errorState: __il::Gc<__il::Il2CppObject>);
        }
    }
}
