use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberX509CertificateUtility")]
cordl_type! {
    #[il2cpp("", "BeatSaberX509CertificateUtility", feature = "BeatSaberX509CertificateUtility")]
    class BeatSaberX509CertificateUtility: __il::Il2CppObject {
        methods {
            static fn GetRootCertificates() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>>>;
            static fn GetRootCertificatesRaw() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
