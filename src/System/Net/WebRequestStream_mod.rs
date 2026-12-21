use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebRequestStream")]
cordl_type! {
    #[il2cpp("System.Net", "WebRequestStream", feature = "System+Net+WebRequestStream")]
    class WebRequestStream: crate::System::Net::WebConnectionStream {
        fields {
            pub writeBuffer: __il::Gc<crate::System::IO::MemoryStream>,
            pub requestWritten: bool,
            pub allowBuffering: bool,
            pub sendChunked: bool,
            pub pendingWrite: __il::Gc<crate::System::Net::WebCompletionSource>,
            pub totalWritten: i64,
            pub headers: __il::Gc<__il::Il2CppArray<u8>>,
            pub headersSent: bool,
            pub completeRequestWritten: i32,
            pub chunkTrailerWritten: i32,
            pub _InnerStream_k__BackingField: __il::Gc<crate::System::IO::Stream>,
            pub _KeepAlive_k__BackingField: bool,
        }
        methods {
            inst fn CheckWriteOverflow(contentLength: i64, totalWritten: i64, _cordl_size: i64);
            virtual(43) fn Close_internal(disposed: __il::ByRefMut<bool>);
            inst fn FinishWriting(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetWriteBuffer() -> __il::Gc<crate::System::Net::BufferOffsetSize>;
            inst fn Initialize(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn KillBuffer();
            ctor fn New(connection: __il::Gc<crate::System::Net::WebConnection>, operation: __il::Gc<crate::System::Net::WebOperation>, stream: __il::Gc<crate::System::IO::Stream>, tunnel: __il::Gc<crate::System::Net::WebConnectionTunnel>);
            inst fn ProcessWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn SetHeadersAsync(setInternalLength: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(42) fn TryReadFromBufferedContent(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, result: __il::ByRefMut<i32>) -> bool;
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteAsyncInner(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, completion: __il::Gc<crate::System::Net::WebCompletionSource>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteChunkTrailer() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteChunkTrailer_inner(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteRequestAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(connection: __il::Gc<crate::System::Net::WebConnection>, operation: __il::Gc<crate::System::Net::WebOperation>, stream: __il::Gc<crate::System::IO::Stream>, tunnel: __il::Gc<crate::System::Net::WebConnectionTunnel>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_HasWriteBuffer() -> bool;
            inst fn get_InnerStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn get_KeepAlive() -> bool;
            inst fn get_WriteBufferLength() -> i32;
        }
    }
}
