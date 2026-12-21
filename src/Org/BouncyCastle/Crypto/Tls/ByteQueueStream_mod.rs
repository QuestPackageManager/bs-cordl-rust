use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ByteQueueStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ByteQueueStream", feature = "Org+BouncyCastle+Crypto+Tls+ByteQueueStream")]
    class ByteQueueStream: crate::System::IO::Stream {
        fields {
            pub buffer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ByteQueue>,
        }
        methods {
            virtual(23) fn Flush();
            ctor fn New();
            virtual(43) fn Peek(buf: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(44) fn Read_Il2CppArray0(buf: __il::Gc<__il::Il2CppArray<u8>>) -> i32 = "Read";
            virtual(35) fn Read_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(45) fn Skip(n: i32) -> i32;
            virtual(40) fn WriteByte(b: u8);
            virtual(46) fn Write_Il2CppArray0(buf: __il::Gc<__il::Il2CppArray<u8>>) = "Write";
            virtual(38) fn Write_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "Write";
            inst fn _ctor() = ".ctor";
            virtual(42) fn get_Available() -> i32;
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
