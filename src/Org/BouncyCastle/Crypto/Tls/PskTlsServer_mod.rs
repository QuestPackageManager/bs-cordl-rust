use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+PskTlsServer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "PskTlsServer", feature = "Org+BouncyCastle+Crypto+Tls+PskTlsServer")]
    class PskTlsServer: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsServer {
        fields {
            pub mPskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>,
        }
        methods {
            virtual(71) fn CreatePskKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(47) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(62) fn GetCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            virtual(70) fn GetDHParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            virtual(64) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(69) fn GetRsaEncryptionCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsEncryptionCredentials>;
            ctor fn New_TlsCipherFactory_TlsPskIdentityManager1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>);
            ctor fn New_TlsPskIdentityManager0(pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>);
            inst fn _ctor_TlsCipherFactory_TlsPskIdentityManager1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>) = ".ctor";
            inst fn _ctor_TlsPskIdentityManager0(pskIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentityManager>) = ".ctor";
        }
    }
}
