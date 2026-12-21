use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsServerProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsServerProtocol", feature = "Org+BouncyCastle+Crypto+Tls+TlsServerProtocol")]
    class TlsServerProtocol: crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol {
        fields {
            pub mTlsServer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServer>,
            pub mTlsServerContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServerContextImpl>,
            pub mKeyExchange: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>,
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>,
            pub mCertificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>,
            pub mClientCertificateType: i16,
            pub mPrepareFinishHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>,
        }
        methods {
            virtual(51) fn Accept(tlsServer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServer>);
            virtual(17) fn CleanupHandshake();
            virtual(63) fn ExpectCertificateVerifyMessage() -> bool;
            virtual(9) fn HandleAlertWarningMessage(alertDescription: u8);
            virtual(14) fn HandleHandshakeMessage(_cordl_type: u8, buf: __il::Gc<crate::System::IO::MemoryStream>);
            ctor fn New_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(52) fn NotifyClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(53) fn ReceiveCertificateMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(54) fn ReceiveCertificateVerifyMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(55) fn ReceiveClientHelloMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(56) fn ReceiveClientKeyExchangeMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(57) fn SendCertificateRequestMessage(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            virtual(58) fn SendCertificateStatusMessage(certificateStatus: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>);
            virtual(59) fn SendNewSessionTicketMessage(newSessionTicket: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>);
            virtual(61) fn SendServerHelloDoneMessage();
            virtual(60) fn SendServerHelloMessage();
            virtual(62) fn SendServerKeyExchangeMessage(serverKeyExchange: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            virtual(5) fn get_Context() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>;
            virtual(6) fn get_ContextAdmin() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsContext>;
            virtual(7) fn get_Peer() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>;
        }
    }
}
