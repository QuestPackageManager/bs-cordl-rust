use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsCipherFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsCipherFactory", feature = "Org+BouncyCastle+Crypto+Tls+TlsCipherFactory")]
    interface TlsCipherFactory, contract = TlsCipherFactory_Methods {
        methods {
            virtual(0) fn CreateCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, encryptionAlgorithm: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
        }
    }
}
