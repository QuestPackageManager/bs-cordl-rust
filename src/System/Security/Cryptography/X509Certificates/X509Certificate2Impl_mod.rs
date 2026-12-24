use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2Impl")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2Impl", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2Impl")]
    class X509Certificate2Impl: crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl, contract = X509Certificate2Impl_Methods {
        methods {
            abstract(32) fn AppendPrivateKeyInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn CopyWithPrivateKey(privateKey: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImpl>;
            abstract(30) fn GetNameInfo(nameType: crate::System::Security::Cryptography::X509Certificates::X509NameType, forIssuer: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            abstract(31) fn Verify(thisCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn _ctor() = ".ctor";
            abstract(22) fn get_Extensions() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Extension>>>;
            abstract(29) fn get_IntermediateCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateImplCollection>;
            abstract(23) fn get_IssuerName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            abstract(24) fn get_PrivateKey() -> __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>;
            abstract(26) fn get_SignatureAlgorithm() -> __il::Gc<__il::Il2CppString>;
            abstract(27) fn get_SubjectName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            abstract(28) fn get_Version() -> i32;
            abstract(25) fn set_PrivateKey(value: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
        }
    }
}
