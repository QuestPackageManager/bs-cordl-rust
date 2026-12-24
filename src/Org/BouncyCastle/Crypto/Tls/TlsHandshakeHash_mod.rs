use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsHandshakeHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsHandshakeHash", feature = "Org+BouncyCastle+Crypto+Tls+TlsHandshakeHash")]
    interface TlsHandshakeHash, contract = TlsHandshakeHash_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        methods {
            virtual(5) fn ForkPrfHash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            virtual(6) fn GetFinalHash(hashAlgorithm: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            virtual(1) fn NotifyPrfDetermined() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(3) fn SealHashAlgorithms();
            virtual(4) fn StopTracking() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(2) fn TrackHashAlgorithm(hashAlgorithm: u8);
        }
    }
}
