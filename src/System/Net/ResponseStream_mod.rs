use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ResponseStream")]
cordl_type! {
    #[il2cpp("System.Net", "ResponseStream", feature = "System+Net+ResponseStream")]
    class ResponseStream: crate::System::IO::Stream {
        fields {
            pub response: __il::Gc<crate::System::Net::HttpListenerResponse>,
            pub ignore_errors: bool,
            pub disposed: bool,
            pub trailer_sent: bool,
            pub stream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(21) fn Close();
            virtual(26) fn EndRead(ares: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(ares: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            static fn GetChunkSizeBytes(_cordl_size: i32, _cordl_final: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetHeaders(closing: bool) -> __il::Gc<crate::System::IO::MemoryStream>;
            inst fn InternalWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, response: __il::Gc<crate::System::Net::HttpListenerResponse>, ignore_errors: bool);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, response: __il::Gc<crate::System::Net::HttpListenerResponse>, ignore_errors: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
