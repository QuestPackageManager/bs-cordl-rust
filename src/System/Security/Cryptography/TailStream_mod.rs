use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+TailStream")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "TailStream", feature = "System+Security+Cryptography+TailStream")]
    class TailStream: crate::System::IO::Stream {
        fields {
            pub _Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _BufferSize: i32,
            pub _BufferIndex: i32,
            pub _BufferFull: bool,
        }
        methods {
            inst fn Clear();
            virtual(22) fn Dispose(disposing: bool);
            virtual(23) fn Flush();
            ctor fn New(bufferSize: i32);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor(bufferSize: i32) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
