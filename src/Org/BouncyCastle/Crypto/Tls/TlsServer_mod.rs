use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsServer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsServer", feature = "Org+BouncyCastle+Crypto+Tls+TlsServer")]
    interface TlsServer, contract = TlsServer_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsPeer,
        }
        methods {
            virtual(14) fn GetCertificateRequest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>;
            virtual(12) fn GetCertificateStatus() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>;
            virtual(11) fn GetCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            virtual(13) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(17) fn GetNewSessionTicket() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>;
            virtual(7) fn GetSelectedCipherSuite() -> i32;
            virtual(8) fn GetSelectedCompressionMethod() -> u8;
            virtual(9) fn GetServerExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(10) fn GetServerSupplementalData() -> __il::Gc<crate::System::Collections::IList>;
            virtual(6) fn GetServerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(0) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServerContext>);
            virtual(16) fn NotifyClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(1) fn NotifyClientVersion(clientVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(2) fn NotifyFallback(isFallback: bool);
            virtual(3) fn NotifyOfferedCipherSuites(offeredCipherSuites: __il::Gc<__il::Il2CppArray<i32>>);
            virtual(4) fn NotifyOfferedCompressionMethods(offeredCompressionMethods: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ProcessClientExtensions(clientExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(15) fn ProcessClientSupplementalData(clientSupplementalData: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
