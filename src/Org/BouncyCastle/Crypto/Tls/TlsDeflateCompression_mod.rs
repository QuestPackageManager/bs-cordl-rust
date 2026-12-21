use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDeflateCompression")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDeflateCompression", feature = "Org+BouncyCastle+Crypto+Tls+TlsDeflateCompression")]
    class TlsDeflateCompression: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCompression,
        }
        fields {
            pub zIn: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
            pub zOut: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
        }
        consts {
            LEVEL_DEFAULT: i32 = -1i32;
            LEVEL_FASTEST: i32 = 1i32;
            LEVEL_NONE: i32 = 0i32;
            LEVEL_SMALLEST: i32 = 9i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+TlsDeflateCompression+DeflateOutputStream")]
            pub DeflateOutputStream = crate::Org::BouncyCastle::Crypto::Tls::TlsDeflateCompression_DeflateOutputStream;
        }
        methods {
            virtual(6) fn Compress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(7) fn Decompress(output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_0();
            ctor fn New_i32_1(level: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(level: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDeflateCompression+DeflateOutputStream"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDeflateCompression/DeflateOutputStream", feature = "Org+BouncyCastle+Crypto+Tls+TlsDeflateCompression+DeflateOutputStream")]
    class TlsDeflateCompression_DeflateOutputStream: crate::Org::BouncyCastle::Utilities::Zlib::ZOutputStream {
        methods {
            virtual(23) fn Flush();
            ctor fn New(output: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, compress: bool);
            inst fn _ctor(output: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, compress: bool) = ".ctor";
        }
    }
}
