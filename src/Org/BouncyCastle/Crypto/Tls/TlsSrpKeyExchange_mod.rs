use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSrpKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSrpKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsSrpKeyExchange")]
    class TlsSrpKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsKeyExchange {
        fields {
            pub mTlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>,
            pub mGroupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>,
            pub mIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPassword: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub mSrpGroup: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>,
            pub mSrpClient: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::Srp::Srp6Client>,
            pub mSrpServer: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::Srp::Srp6Server>,
            pub mSrpPeerCredentials: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub mSrpVerifier: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub mSrpSalt: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>,
        }
        methods {
            static fn CreateSigner(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>;
            virtual(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            virtual(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(20) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            virtual(35) fn InitVerifyer(tlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>, algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New_Il2CppArray_Il2CppArray0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_TlsSrpLoginParameters2(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, identity: __il::Gc<__il::Il2CppArray<u8>>, loginParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpLoginParameters>);
            ctor fn New_TlsSrpGroupVerifier_Il2CppArray_Il2CppArray1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, groupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(21) fn SkipServerCredentials();
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            inst fn _ctor_Il2CppArray_Il2CppArray0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_TlsSrpLoginParameters2(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, identity: __il::Gc<__il::Il2CppArray<u8>>, loginParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpLoginParameters>) = ".ctor";
            inst fn _ctor_TlsSrpGroupVerifier_Il2CppArray_Il2CppArray1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, groupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(24) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
