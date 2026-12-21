use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+ZDeflaterOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "ZDeflaterOutputStream", feature = "Org+BouncyCastle+Utilities+Zlib+ZDeflaterOutputStream")]
    class ZDeflaterOutputStream: crate::System::IO::Stream {
        fields {
            pub z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
            pub flushLevel: i32,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf1: __il::Gc<__il::Il2CppArray<u8>>,
            pub outp: __il::Gc<crate::System::IO::Stream>,
        }
        consts {
            BUFSIZE: i32 = 4192i32;
        }
        methods {
            virtual(21) fn Close();
            inst fn End();
            inst fn Finish();
            virtual(23) fn Flush();
            ctor fn New_Stream0(outp: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32_1(outp: __il::Gc<crate::System::IO::Stream>, level: i32);
            ctor fn New_i32__cordl_bool2(outp: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor_Stream0(outp: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32_1(outp: __il::Gc<crate::System::IO::Stream>, level: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool2(outp: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
