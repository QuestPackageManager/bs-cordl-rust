use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsServer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsServer", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsServer")]
    class DefaultTlsServer: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsServer, contract = DefaultTlsServer_Methods {
        methods {
            virtual(74) fn CreateDHKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(75) fn CreateDheKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(76) fn CreateECDHKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(77) fn CreateECDheKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(78) fn CreateRsaKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(47) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(62) fn GetCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            virtual(73) fn GetDHParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            virtual(69) fn GetDsaSignerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>;
            virtual(70) fn GetECDsaSignerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>;
            virtual(64) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(71) fn GetRsaEncryptionCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsEncryptionCredentials>;
            virtual(72) fn GetRsaSignerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>;
            ctor fn New_0();
            ctor fn New_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>) = ".ctor";
        }
    }
}
