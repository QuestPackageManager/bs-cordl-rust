use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsClient")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsClient", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsClient")]
    class DefaultTlsClient: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsClient, contract = DefaultTlsClient_Methods {
        fields {
            pub mDHVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>,
        }
        methods {
            virtual(65) fn CreateDHKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(66) fn CreateDheKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(67) fn CreateECDHKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(68) fn CreateECDheKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(69) fn CreateRsaKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(54) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(61) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            ctor fn New_0();
            ctor fn New_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>);
            ctor fn New_TlsCipherFactory_TlsDHVerifier2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>) = ".ctor";
            inst fn _ctor_TlsCipherFactory_TlsDHVerifier2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>) = ".ctor";
        }
    }
}
