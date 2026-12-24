use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2ImplUnix"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2ImplUnix", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2ImplUnix")]
    class X509Certificate2ImplUnix: crate::System::Security::Cryptography::X509Certificates::X509Certificate2Impl, contract = X509Certificate2ImplUnix_Methods {
        fields {
            pub readCertData: bool,
            pub certData: crate::Internal::Cryptography::Pal::CertificateData,
        }
        methods {
            inst fn AppendPrivateKeyInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn EnsureCertData();
            inst fn GetNameInfo(nameType: crate::System::Security::Cryptography::X509Certificates::X509NameType, forIssuer: bool) -> __il::Gc<__il::Il2CppString>;
            abstract(33) fn GetRawCertData() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Extension>>>;
            inst fn get_Issuer() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IssuerName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            inst fn get_KeyAlgorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyAlgorithmParameters() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_NotAfter() -> crate::System::DateTime;
            inst fn get_NotBefore() -> crate::System::DateTime;
            inst fn get_PublicKeyValue() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_SerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Subject() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SubjectName() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>;
            inst fn get_Thumbprint() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Version() -> i32;
        }
    }
}
