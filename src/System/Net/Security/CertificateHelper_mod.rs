use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+CertificateHelper")]
cordl_type! {
    #[il2cpp("System.Net.Security", "CertificateHelper", feature = "System+Net+Security+CertificateHelper")]
    class CertificateHelper: __il::Il2CppObject {
        methods {
            static fn GetEligibleClientCertificate_2() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2> = "GetEligibleClientCertificate";
            static fn GetEligibleClientCertificate_X509Certificate2Collection1(candidateCerts: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2> = "GetEligibleClientCertificate";
            static fn GetEligibleClientCertificate_X509CertificateCollection0(candidateCerts: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2> = "GetEligibleClientCertificate";
            static fn IsValidClientCertificate(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            static fn IsValidForClientAuthenticationEKU(eku: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509EnhancedKeyUsageExtension>) -> bool;
            static fn IsValidForDigitalSignatureUsage(ku: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509KeyUsageExtension>) -> bool;
        }
    }
}
