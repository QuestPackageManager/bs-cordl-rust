use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsServerProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsServerProtocol", feature = "Org+BouncyCastle+Crypto+Tls+DtlsServerProtocol")]
    class DtlsServerProtocol: crate::Org::BouncyCastle::Crypto::Tls::DtlsProtocol {
        fields {
            pub mVerifyRequests: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsServerProtocol+ServerHandshakeState")]
            pub ServerHandshakeState = crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState;
        }
        methods {
            virtual(8) fn AbortServerHandshake(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>, alertDescription: u8);
            virtual(7) fn Accept(server: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServer>, transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsTransport>;
            virtual(21) fn ExpectCertificateVerifyMessage(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>) -> bool;
            virtual(11) fn GenerateCertificateRequest(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn GenerateCertificateStatus(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, certificateStatus: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(13) fn GenerateNewSessionTicket(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, newSessionTicket: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn GenerateServerHello(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn InvalidateSession(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>);
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(15) fn NotifyClientCertificate(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(17) fn ProcessCertificateVerify(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>, prepareFinishHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>);
            virtual(16) fn ProcessClientCertificate(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(18) fn ProcessClientHello(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(19) fn ProcessClientKeyExchange(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(20) fn ProcessClientSupplementalData(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn ServerHandshake(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsServerProtocol_ServerHandshakeState>, recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsTransport>;
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            virtual(5) fn get_VerifyRequests() -> bool;
            virtual(6) fn set_VerifyRequests(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsServerProtocol+ServerHandshakeState")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsServerProtocol/ServerHandshakeState", feature = "Org+BouncyCastle+Crypto+Tls+DtlsServerProtocol+ServerHandshakeState")]
    class DtlsServerProtocol_ServerHandshakeState: __il::Il2CppObject {
        fields {
            pub server: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServer>,
            pub serverContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServerContextImpl>,
            pub tlsSession: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>,
            pub sessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>,
            pub sessionParametersBuilder: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>,
            pub offeredCipherSuites: __il::Gc<__il::Il2CppArray<i32>>,
            pub offeredCompressionMethods: __il::Gc<__il::Il2CppArray<u8>>,
            pub clientExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub serverExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub resumedSession: bool,
            pub secure_renegotiation: bool,
            pub allowCertificateStatus: bool,
            pub expectSessionTicket: bool,
            pub keyExchange: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>,
            pub serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>,
            pub certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>,
            pub clientCertificateType: i16,
            pub clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
