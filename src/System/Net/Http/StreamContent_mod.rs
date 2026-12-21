use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+StreamContent")]
cordl_type! {
    #[il2cpp("System.Net.Http", "StreamContent", feature = "System+Net+Http+StreamContent")]
    class StreamContent: crate::System::Net::Http::HttpContent {
        fields {
            pub content: __il::Gc<crate::System::IO::Stream>,
            pub bufferSize: i32,
            pub cancellationToken: crate::System::Threading::CancellationToken,
            pub startPosition: i64,
            pub contentCopied: bool,
        }
        methods {
            virtual(5) fn CreateContentReadStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            virtual(6) fn Dispose(disposing: bool);
            ctor fn New_CancellationToken2(content: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken);
            ctor fn New_Stream0(content: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32_1(content: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
            virtual(7) fn SerializeToStreamAsync(stream: __il::Gc<crate::System::IO::Stream>, context: __il::Gc<crate::System::Net::TransportContext>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(8) fn TryComputeLength(length: __il::ByRefMut<i64>) -> bool;
            inst fn _ctor_CancellationToken2(content: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn _ctor_Stream0(content: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32_1(content: __il::Gc<crate::System::IO::Stream>, bufferSize: i32) = ".ctor";
        }
    }
}
