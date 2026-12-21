use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsECDheKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsECDheKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsECDheKeyExchange")]
    class TlsECDheKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::TlsECDHKeyExchange {
        fields {
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>,
        }
        methods {
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(35) fn InitVerifyer(tlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>, algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(30) fn ProcessClientCredentials(clientCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            virtual(28) fn ValidateCertificateRequest(certificateRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>);
            inst fn _ctor(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, clientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>, serverECPointFormats: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
