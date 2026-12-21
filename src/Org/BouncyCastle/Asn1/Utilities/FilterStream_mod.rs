use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Utilities+FilterStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Utilities", "FilterStream", feature = "Org+BouncyCastle+Asn1+Utilities+FilterStream")]
    class FilterStream: crate::System::IO::Stream {
        fields {
            pub s: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(21) fn Close();
            virtual(23) fn Flush();
            ctor fn New(s: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(value: u8);
            inst fn _ctor(s: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
