use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsStream", feature = "Org+BouncyCastle+Crypto+Tls+TlsStream")]
    class TlsStream: crate::System::IO::Stream {
        fields {
            pub handler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>,
        }
        methods {
            virtual(21) fn Close();
            virtual(23) fn Flush();
            ctor fn New(handler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>);
            virtual(35) fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(handler: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsProtocol>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
