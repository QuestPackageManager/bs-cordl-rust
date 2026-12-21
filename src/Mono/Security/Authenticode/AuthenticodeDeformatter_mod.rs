use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Authenticode+AuthenticodeDeformatter")]
cordl_type! {
    #[il2cpp("Mono.Security.Authenticode", "AuthenticodeDeformatter", feature = "Mono+Security+Authenticode+AuthenticodeDeformatter")]
    class AuthenticodeDeformatter: crate::Mono::Security::Authenticode::AuthenticodeBase {
        fields {
            pub filename: __il::Gc<__il::Il2CppString>,
            pub rawdata: __il::Gc<__il::Il2CppArray<u8>>,
            pub hash: __il::Gc<__il::Il2CppArray<u8>>,
            pub coll: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub signedHash: __il::Gc<crate::Mono::Security::ASN1>,
            pub timestamp: crate::System::DateTime,
            pub signingCertificate: __il::Gc<crate::Mono::Security::X509::X509Certificate>,
            pub reason: i32,
            pub trustedRoot: bool,
            pub trustedTimestampRoot: bool,
            pub entry: __il::Gc<__il::Il2CppArray<u8>>,
            pub signerChain: __il::Gc<crate::Mono::Security::X509::X509Chain>,
            pub timestampChain: __il::Gc<crate::Mono::Security::X509::X509Chain>,
        }
        methods {
            inst fn CheckSignature() -> bool;
            inst fn CompareIssuerSerial(issuer: __il::Gc<__il::Il2CppString>, serial: __il::Gc<__il::Il2CppArray<u8>>, x509: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(rawData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reset();
            inst fn VerifyCounterSignature(cs: __il::Gc<crate::Mono::Security::PKCS7_SignerInfo>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn VerifySignature(sd: __il::Gc<crate::Mono::Security::PKCS7_SignedData>, calculatedMessageDigest: __il::Gc<__il::Il2CppArray<u8>>, ha: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(rawData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_SigningCertificate() -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            inst fn set_RawData(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
