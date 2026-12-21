use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsECDHKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsECDHKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsECDHKeyExchange")]
    class TlsECDHKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsKeyExchange {
        fields {
            pub mTlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>,
            pub mNamedCurves: __il::Gc<__il::Il2CppArray<i32>>,
            pub mClientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mAgreementCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAgreementCredentials>,
            pub mECAgreePrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mECAgreePublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>,
        }
        methods {
            virtual(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(20) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            ctor fn New(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(31) fn ProcessClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(21) fn SkipServerCredentials();
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            inst fn _ctor(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(24) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
