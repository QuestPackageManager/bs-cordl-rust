use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsNullCompression")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsNullCompression", feature = "Org+BouncyCastle+Crypto+Tls+TlsNullCompression")]
    class TlsNullCompression: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCompression,
        }
        methods {
            virtual(6) fn Compress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(7) fn Decompress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
