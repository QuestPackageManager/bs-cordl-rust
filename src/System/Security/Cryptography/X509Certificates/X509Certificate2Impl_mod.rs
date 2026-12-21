use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2Impl")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2Impl", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2Impl")]
    class X509Certificate2Impl: crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl {
        methods {
            virtual(32) fn AppendPrivateKeyInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn CopyWithPrivateKey(privateKey: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            virtual(30) fn GetNameInfo(nameType: crate::System::Security::Cryptography::X509Certificates::X509NameType, forIssuer: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(31) fn Verify(thisCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_Extensions() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Extension>>>;
            virtual(29) fn get_IntermediateCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>;
            virtual(23) fn get_IssuerName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            virtual(24) fn get_PrivateKey() -> __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>;
            virtual(26) fn get_SignatureAlgorithm() -> __il::Gc<__il::Il2CppString>;
            virtual(27) fn get_SubjectName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            virtual(28) fn get_Version() -> i32;
            virtual(25) fn set_PrivateKey(value: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
        }
    }
}
