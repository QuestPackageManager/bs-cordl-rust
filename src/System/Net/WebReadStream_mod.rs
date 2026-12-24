use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebReadStream")]
cordl_type! {
    #[il2cpp("System.Net", "WebReadStream", feature = "System+Net+WebReadStream")]
    class WebReadStream: crate::System::IO::Stream, contract = WebReadStream_Methods {
        fields {
            pub _Operation_k__BackingField: __il::Gc<crate::System::Net::WebOperation>,
            pub _InnerStream_k__BackingField: __il::Gc<crate::System::IO::Stream>,
            pub disposed: bool,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(r: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(43) fn FinishReading(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(23) fn Flush();
            inst fn GetException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            ctor fn New(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>);
            abstract(42) fn ProcessReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            inst fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor(operation: __il::Gc<crate::System::Net::WebOperation>, innerStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_InnerStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(12) fn get_Length() -> i64;
            inst fn get_Operation() -> __il::Gc<crate::System::Net::WebOperation>;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
