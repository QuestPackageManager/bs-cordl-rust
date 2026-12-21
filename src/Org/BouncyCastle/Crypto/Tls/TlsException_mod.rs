use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsException", feature = "Org+BouncyCastle+Crypto+Tls+TlsException")]
    class TlsException: crate::System::IO::IOException {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
