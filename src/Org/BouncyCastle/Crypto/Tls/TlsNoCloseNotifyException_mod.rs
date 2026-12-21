use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsNoCloseNotifyException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsNoCloseNotifyException", feature = "Org+BouncyCastle+Crypto+Tls+TlsNoCloseNotifyException")]
    class TlsNoCloseNotifyException: crate::System::IO::EndOfStreamException {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
