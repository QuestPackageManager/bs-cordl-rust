use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebResponseStream")]
cordl_type! {
    #[il2cpp("System.Net", "WebResponseStream", feature = "System+Net+WebResponseStream")]
    class WebResponseStream: crate::System::Net::WebConnectionStream {
        fields {
            pub innerStream: __il::Gc<crate::System::Net::WebReadStream>,
            pub nextReadCalled: bool,
            pub bufferedEntireContent: bool,
            pub pendingRead: __il::Gc<crate::System::Net::WebCompletionSource>,
            pub locker: __il::Gc<__il::Il2CppObject>,
            pub nestedRead: i32,
            pub read_eof: bool,
            pub _RequestStream_k__BackingField: __il::Gc<crate::System::Net::WebRequestStream>,
            pub _Headers_k__BackingField: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub _StatusCode_k__BackingField: crate::System::Net::HttpStatusCode,
            pub _StatusDescription_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Version_k__BackingField: __il::Gc<crate::System::Version>,
            pub _KeepAlive_k__BackingField: bool,
            pub _ChunkedRead_k__BackingField: bool,
        }
        methods {
            virtual(43) fn Close_internal(disposed: __il::ByRefMut<bool>);
            inst fn GetReadException(status: crate::System::Net::WebExceptionStatus, error: __il::Gc<crate::System::Exception>, _cordl_where: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::WebException>;
            inst fn GetResponse(buffer: __il::Gc<crate::System::Net::BufferOffsetSize>, pos: __il::ByRefMut<i32>, state: __il::ByRefMut<crate::System::Net::ReadState>) -> bool;
            inst fn InitReadAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Initialize(buffer: __il::Gc<crate::System::Net::BufferOffsetSize>);
            ctor fn New(request: __il::Gc<crate::System::Net::WebRequestStream>);
            inst fn ProcessRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn ReadAllAsync(resending: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ReadAllAsyncInner(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(42) fn TryReadFromBufferedContent(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<i32>) -> bool;
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(request: __il::Gc<crate::System::Net::WebRequestStream>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_ChunkedRead() -> bool;
            inst fn get_ExpectContent() -> bool;
            inst fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            inst fn get_KeepAlive() -> bool;
            inst fn get_RequestStream() -> __il::Gc<crate::System::Net::WebRequestStream>;
            inst fn get_StatusCode() -> crate::System::Net::HttpStatusCode;
            inst fn get_StatusDescription() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<crate::System::Version>;
            inst fn set_ChunkedRead(value: bool);
            inst fn set_Headers(value: __il::Gc<crate::System::Net::WebHeaderCollection>);
            inst fn set_KeepAlive(value: bool);
            inst fn set_StatusCode(value: crate::System::Net::HttpStatusCode);
            inst fn set_StatusDescription(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: __il::Gc<crate::System::Version>);
        }
    }
}
