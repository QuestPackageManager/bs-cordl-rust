use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsKeyExchange")]
    interface TlsKeyExchange, contract = TlsKeyExchange_Methods {
        methods {
            virtual(12) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(14) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            virtual(11) fn ProcessClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(10) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(13) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(3) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(2) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(7) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(9) fn SkipClientCredentials();
            virtual(1) fn SkipServerCredentials();
            virtual(6) fn SkipServerKeyExchange();
            virtual(8) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            virtual(4) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
