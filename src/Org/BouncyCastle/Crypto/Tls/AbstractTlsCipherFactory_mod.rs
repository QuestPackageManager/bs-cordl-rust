use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsCipherFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsCipherFactory", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsCipherFactory")]
    class AbstractTlsCipherFactory: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory,
        }
        methods {
            virtual(5) fn CreateCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, encryptionAlgorithm: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
