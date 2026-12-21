use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsClientProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsClientProtocol", feature = "Org+BouncyCastle+Crypto+Tls+TlsClientProtocol")]
    class TlsClientProtocol: crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol {
        fields {
            pub mTlsClient: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClient>,
            pub mTlsClientContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClientContextImpl>,
            pub mSelectedSessionID: __il::Gc<__il::Il2CppArray<u8>>,
            pub mKeyExchange: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>,
            pub mAuthentication: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>,
            pub mCertificateStatus: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>,
            pub mCertificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>,
        }
        methods {
            virtual(17) fn CleanupHandshake();
            virtual(51) fn Connect(tlsClient: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClient>);
            virtual(14) fn HandleHandshakeMessage(_cordl_type: u8, buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(52) fn HandleSupplementalData(serverSupplementalData: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(53) fn ReceiveNewSessionTicketMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(54) fn ReceiveServerHelloMessage(buf: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(55) fn SendCertificateVerifyMessage(certificateVerify: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DigitallySigned>);
            virtual(56) fn SendClientHelloMessage();
            virtual(57) fn SendClientKeyExchangeMessage();
            inst fn _ctor_SecureRandom2(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            virtual(5) fn get_Context() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>;
            virtual(6) fn get_ContextAdmin() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsContext>;
            virtual(7) fn get_Peer() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPeer>;
        }
    }
}
