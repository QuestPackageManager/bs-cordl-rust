use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsPskKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsPskKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsPskKeyExchange")]
    class TlsPskKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsKeyExchange {
        fields {
            pub mPskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>,
            pub mPskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>,
            pub mDHVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>,
            pub mDHParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
            pub mNamedCurves: __il::Gc<__il::Il2CppArray<i32>>,
            pub mClientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPskIdentityHint: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPsk: __il::Gc<__il::Il2CppArray<u8>>,
            pub mDHAgreePrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>,
            pub mDHAgreePublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>,
            pub mECAgreePrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mECAgreePublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
            pub mServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mRsaServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsEncryptionCredentials>,
            pub mPremasterSecret: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn GenerateOtherSecret(pskLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_DHParameters_Il2CppArray0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_TlsDHVerifier_DHParameters_Il2CppArray1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(21) fn SkipServerCredentials();
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            virtual(36) fn ValidateRsaPublicKey(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>;
            inst fn _ctor_DHParameters_Il2CppArray0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_TlsDHVerifier_DHParameters_Il2CppArray1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(24) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
