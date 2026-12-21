use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsRsaKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsRsaKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsRsaKeyExchange")]
    class TlsRsaKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsKeyExchange {
        fields {
            pub mServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mRsaServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsEncryptionCredentials>,
            pub mPremasterSecret: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(21) fn SkipServerCredentials();
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            virtual(35) fn ValidateRsaPublicKey(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>;
            inst fn _ctor(supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>) = ".ctor";
        }
    }
}
