use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsCompression")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsCompression", feature = "Org+BouncyCastle+Crypto+Tls+TlsCompression")]
    interface TlsCompression, contract = TlsCompression_Methods {
        methods {
            virtual(0) fn Compress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(1) fn Decompress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
