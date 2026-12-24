use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsClient")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsClient", feature = "Org+BouncyCastle+Crypto+Tls+TlsClient")]
    interface TlsClient, contract = TlsClient_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsPeer,
        }
        methods {
            virtual(15) fn GetAuthentication() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>;
            virtual(5) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(7) fn GetClientExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(16) fn GetClientSupplementalData() -> __il::Gc<crate::System::Collections::IList>;
            virtual(6) fn GetCompressionMethods() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(1) fn GetSessionToResume() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>;
            virtual(0) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClientContext>);
            virtual(17) fn NotifyNewSessionTicket(newSessionTicket: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>);
            virtual(10) fn NotifySelectedCipherSuite(selectedCipherSuite: i32);
            virtual(11) fn NotifySelectedCompressionMethod(selectedCompressionMethod: u8);
            virtual(8) fn NotifyServerVersion(selectedVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(9) fn NotifySessionID(sessionID: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(12) fn ProcessServerExtensions(serverExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(13) fn ProcessServerSupplementalData(serverSupplementalData: __il::Gc<crate::System::Collections::IList>);
            virtual(2) fn get_ClientHelloRecordLayerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(3) fn get_ClientVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(4) fn get_IsFallback() -> bool;
        }
    }
}
