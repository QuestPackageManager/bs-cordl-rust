use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDHKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDHKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsDHKeyExchange")]
    class TlsDHKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsKeyExchange {
        fields {
            pub mTlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>,
            pub mDHVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>,
            pub mDHParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
            pub mServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mAgreementCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAgreementCredentials>,
            pub mDHAgreePrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>,
            pub mDHAgreePublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>,
        }
        methods {
            virtual(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(20) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            ctor fn New_DHParameters0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            ctor fn New_TlsDHVerifier_DHParameters1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            virtual(31) fn ProcessClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(21) fn SkipServerCredentials();
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            inst fn _ctor_DHParameters0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn _ctor_TlsDHVerifier_DHParameters1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            virtual(24) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
