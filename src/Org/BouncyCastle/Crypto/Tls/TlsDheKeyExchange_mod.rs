use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDheKeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDheKeyExchange", feature = "Org+BouncyCastle+Crypto+Tls+TlsDheKeyExchange")]
    class TlsDheKeyExchange: crate::Org::BouncyCastle::Crypto::Tls::TlsDHKeyExchange {
        fields {
            pub mServerCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>,
        }
        methods {
            virtual(25) fn GenerateServerKeyExchange() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(35) fn InitVerifyer(tlsSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSigner>, algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            ctor fn New_DHParameters0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            ctor fn New_TlsDHVerifier_DHParameters1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            virtual(23) fn ProcessServerCredentials(serverCredentials: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>);
            virtual(27) fn ProcessServerKeyExchange(input: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_DHParameters0(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn _ctor_TlsDHVerifier_DHParameters1(keyExchange: i32, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
        }
    }
}
