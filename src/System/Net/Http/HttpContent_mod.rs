use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpContent", feature = "System+Net+Http+HttpContent")]
    class HttpContent: __il::Il2CppObject, contract = HttpContent_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub buffer: __il::Gc<crate::System::Net::Http::HttpContent_FixedMemoryStream>,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub disposed: bool,
            pub headers: __il::Gc<crate::System::Net::Http::Headers::HttpContentHeaders>,
        }
        types {
            #[cfg(feature = "System+Net+Http+HttpContent+FixedMemoryStream")]
            pub FixedMemoryStream = crate::System::Net::Http::HttpContent_FixedMemoryStream;
        }
        methods {
            inst fn CopyToAsync_Stream0(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CopyToAsync";
            inst fn CopyToAsync_TransportContext1(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CopyToAsync";
            virtual(5) fn CreateContentReadStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            static fn CreateFixedMemoryStream(maxBufferSize: i64) -> __il::Gc<crate::System::Net::Http::HttpContent_FixedMemoryStream>;
            inst fn Dispose_0() = "Dispose";
            virtual(6) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn GetEncodingFromBuffer(buffer: __il::Gc<__il::Il2CppArray<u8>>, length: i32, preambleLength: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Text::Encoding>;
            inst fn LoadIntoBufferAsync_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "LoadIntoBufferAsync";
            inst fn LoadIntoBufferAsync_i64_1(maxBufferSize: i64) -> __il::Gc<crate::System::Threading::Tasks::Task> = "LoadIntoBufferAsync";
            ctor fn New();
            inst fn ReadAsByteArrayAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            inst fn ReadAsStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            inst fn ReadAsStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            abstract(7) fn SerializeToStreamAsync(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SerializeToStreamAsync_internal(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn StartsWith(array: __il::Gc<__il::Il2CppArray<u8>>, length: i32, value: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            abstract(8) fn TryComputeLength(length: __il::ByRefMut<i64>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Headers() -> __il::Gc<crate::System::Net::Http::Headers::HttpContentHeaders>;
            inst fn get_LoadedBufferLength() -> crate::System::Nullable_1<i64>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+HttpContent+FixedMemoryStream")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpContent/FixedMemoryStream", feature = "System+Net+Http+HttpContent+FixedMemoryStream")]
    class HttpContent_FixedMemoryStream: crate::System::IO::MemoryStream {
        fields {
            pub maxSize: i64,
        }
        methods {
            inst fn CheckOverflow(count: i32);
            ctor fn New(maxSize: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(value: u8);
            inst fn _ctor(maxSize: i64) = ".ctor";
        }
    }
}
