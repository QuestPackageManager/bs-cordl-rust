use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsClientProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsClientProtocol", feature = "Org+BouncyCastle+Crypto+Tls+DtlsClientProtocol")]
    class DtlsClientProtocol: crate::Org::BouncyCastle::Crypto::Tls::DtlsProtocol {
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsClientProtocol+ClientHandshakeState")]
            pub ClientHandshakeState = crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState;
        }
        methods {
            virtual(6) fn AbortClientHandshake(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>, alertDescription: u8);
            virtual(7) fn ClientHandshake(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsTransport>;
            virtual(5) fn Connect(client: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClient>, transport: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsTransport>;
            virtual(8) fn GenerateCertificateVerify(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, certificateVerify: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DigitallySigned>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn GenerateClientHello(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, client: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClient>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GenerateClientKeyExchange(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn InvalidateSession(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>);
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            static fn PatchClientHelloWithCookie(clientHelloBody: __il::Gc<__il::Il2CppArray<u8>>, cookie: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn ProcessCertificateRequest(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(13) fn ProcessCertificateStatus(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(14) fn ProcessHelloVerifyRequest(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(15) fn ProcessNewSessionTicket(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(16) fn ProcessServerCertificate(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
            virtual(17) fn ProcessServerHello(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(18) fn ProcessServerKeyExchange(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(19) fn ProcessServerSupplementalData(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, body: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(20) fn ReportServerVersion(state: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsClientProtocol_ClientHandshakeState>, server_version: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsClientProtocol+ClientHandshakeState")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsClientProtocol/ClientHandshakeState", feature = "Org+BouncyCastle+Crypto+Tls+DtlsClientProtocol+ClientHandshakeState")]
    class DtlsClientProtocol_ClientHandshakeState: __il::Il2CppObject {
        fields {
            pub client: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClient>,
            pub clientContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClientContextImpl>,
            pub tlsSession: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>,
            pub sessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>,
            pub sessionParametersBuilder: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>,
            pub offeredCipherSuites: __il::Gc<__il::Il2CppArray<i32>>,
            pub clientExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub serverExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub selectedSessionID: __il::Gc<__il::Il2CppArray<u8>>,
            pub resumedSession: bool,
            pub secure_renegotiation: bool,
            pub allowCertificateStatus: bool,
            pub expectSessionTicket: bool,
            pub keyExchange: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>,
            pub authentication: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>,
            pub certificateStatus: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>,
            pub certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>,
            pub clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
