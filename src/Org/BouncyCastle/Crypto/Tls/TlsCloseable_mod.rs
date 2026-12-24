use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsCloseable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsCloseable", feature = "Org+BouncyCastle+Crypto+Tls+TlsCloseable")]
    interface TlsCloseable, contract = TlsCloseable_Methods {
        methods {
            virtual(0) fn Close();
        }
    }
}
