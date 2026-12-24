use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsKeyExchange")]
    class AbstractTlsKeyExchange: __il::Il2CppObject, contract = AbstractTlsKeyExchange_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange,
        }
        fields {
            pub mKeyExchange: i32,
            pub mSupportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>,
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
        }
        methods {
            abstract(32) fn GenerateClientKeyExchange(output: __il::Gc<crate::System::IO::Stream>);
            abstract(34) fn GeneratePremasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(20) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            ctor fn New(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>);
            virtual(19) fn ParseSignature(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DigitallySigned>;
            virtual(31) fn ProcessClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            abstract(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(33) fn ProcessClientKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(22) fn ProcessServerCertificate(serverCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(29) fn SkipClientCredentials();
            abstract(21) fn SkipServerCredentials();
            virtual(26) fn SkipServerKeyExchange();
            abstract(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            inst fn _ctor(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(24) fn get_RequiresServerKeyExchange() -> bool;
        }
    }
}
