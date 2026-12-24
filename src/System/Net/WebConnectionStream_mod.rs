use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebConnectionStream")]
cordl_type! {
    #[il2cpp("System.Net", "WebConnectionStream", feature = "System+Net+WebConnectionStream")]
    class WebConnectionStream: crate::System::IO::Stream, contract = WebConnectionStream_Methods {
        fields {
            pub closed: bool,
            pub disposed: bool,
            pub locker: __il::Gc<__il::Il2CppObject>,
            pub read_timeout: i32,
            pub write_timeout: i32,
            pub _Request_k__BackingField: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub _Connection_k__BackingField: __il::Gc<crate::System::Net::WebConnection>,
            pub _Operation_k__BackingField: __il::Gc<crate::System::Net::WebOperation>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(21) fn Close();
            abstract(43) fn Close_internal(disposed: __il::ByRefMut<bool>);
            virtual(26) fn EndRead(r: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(r: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            inst fn InternalClose();
            ctor fn New(cnc: __il::Gc<crate::System::Net::WebConnection>, operation: __il::Gc<crate::System::Net::WebOperation>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(a: i64, b: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(a: i64);
            abstract(42) fn TryReadFromBufferedContent(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<i32>) -> bool;
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor(cnc: __il::Gc<crate::System::Net::WebConnection>, operation: __il::Gc<crate::System::Net::WebOperation>) = ".ctor";
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            inst fn get_Connection() -> __il::Gc<crate::System::Net::WebConnection>;
            virtual(12) fn get_Length() -> i64;
            inst fn get_Operation() -> __il::Gc<crate::System::Net::WebOperation>;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            inst fn get_Request() -> __il::Gc<crate::System::Net::HttpWebRequest>;
            inst fn get_ServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
