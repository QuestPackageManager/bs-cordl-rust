use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsCredentials", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsCredentials")]
    class AbstractTlsCredentials: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
        }
    }
}
