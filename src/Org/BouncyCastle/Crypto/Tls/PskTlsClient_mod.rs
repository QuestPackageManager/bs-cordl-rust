use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+PskTlsClient")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "PskTlsClient", feature = "Org+BouncyCastle+Crypto+Tls+PskTlsClient")]
    class PskTlsClient: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsClient {
        fields {
            pub mDHVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>,
            pub mPskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>,
        }
        methods {
            virtual(65) fn CreatePskKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(62) fn GetAuthentication() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>;
            virtual(54) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(61) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            ctor fn New_TlsCipherFactory_TlsDHVerifier_TlsPskIdentity2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>);
            ctor fn New_TlsCipherFactory_TlsPskIdentity1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>);
            ctor fn New_TlsPskIdentity0(pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>);
            inst fn _ctor_TlsCipherFactory_TlsDHVerifier_TlsPskIdentity2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>) = ".ctor";
            inst fn _ctor_TlsCipherFactory_TlsPskIdentity1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>) = ".ctor";
            inst fn _ctor_TlsPskIdentity0(pskIdentity: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity>) = ".ctor";
        }
    }
}
