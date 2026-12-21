use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+RequestStream")]
cordl_type! {
    #[il2cpp("System.Net", "RequestStream", feature = "System+Net+RequestStream")]
    class RequestStream: crate::System::IO::Stream {
        fields {
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub offset: i32,
            pub length: i32,
            pub remaining_body: i64,
            pub disposed: bool,
            pub stream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(21) fn Close();
            virtual(26) fn EndRead(ares: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(async_result: __il::Gc<crate::System::IAsyncResult>);
            inst fn FillFromBuffer(buffer: __il::Gc<__il::Il2CppArray<u8>>, off: i32, count: i32) -> i32;
            virtual(23) fn Flush();
            ctor fn New_Stream_Il2CppArray_i32_i32_0(stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            ctor fn New_i64_1(stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32, contentlength: i64);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor_Stream_Il2CppArray_i32_i32_0(stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
            inst fn _ctor_i64_1(stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32, contentlength: i64) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
