use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+BufferedStream")]
cordl_type! {
    #[il2cpp("System.IO", "BufferedStream", feature = "System+IO+BufferedStream")]
    class BufferedStream: crate::System::IO::Stream {
        fields {
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _bufferSize: i32,
            pub _readPos: i32,
            pub _readLen: i32,
            pub _writePos: i32,
            pub _lastSyncCompletedReadTask: __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>,
            pub _asyncActiveSemaphore: __il::Gc<crate::System::Threading::SemaphoreSlim>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn ClearReadBufferBeforeWrite();
            virtual(20) fn CopyTo(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
            virtual(19) fn CopyToAsync(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CopyToAsyncCore(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(41) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn EnsureBufferAllocated();
            inst fn EnsureCanRead();
            inst fn EnsureCanSeek();
            inst fn EnsureCanWrite();
            inst fn EnsureNotClosed();
            inst fn EnsureShadowBufferAllocated();
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FlushAsyncInternal(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FlushRead();
            inst fn FlushWrite();
            inst fn FlushWriteAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LastSyncCompletedReadTask(val: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn LazyEnsureAsyncActiveSemaphoreInitialized() -> __il::Gc<crate::System::Threading::SemaphoreSlim>;
            ctor fn New_Stream0(stream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32_1(stream: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken1(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadByteSlow() -> i32;
            inst fn ReadFromBuffer_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "ReadFromBuffer";
            inst fn ReadFromBuffer_Il2CppArray_i32_i32_ByRefMut2(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, error: __il::ByRefMut<__il::Gc<crate::System::Exception>>) -> i32 = "ReadFromBuffer";
            inst fn ReadFromBuffer_Span_1_1(destination: crate::System::Span_1<u8>) -> i32 = "ReadFromBuffer";
            inst fn ReadFromUnderlyingStreamAsync(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken, bytesAlreadySatisfied: i32, semaphoreLockTask: __il::Gc<crate::System::Threading::Tasks::Task>) -> crate::System::Threading::Tasks::ValueTask_1<i32>;
            virtual(35) fn Read_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(destination: crate::System::Span_1<u8>) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken1(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(40) fn WriteByte(value: u8);
            inst fn WriteToBuffer_Il2CppArray_ByRefMut_ByRefMut0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, count: __il::ByRefMut<i32>) = "WriteToBuffer";
            inst fn WriteToBuffer_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) -> i32 = "WriteToBuffer";
            inst fn WriteToUnderlyingStreamAsync(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken, semaphoreLockTask: __il::Gc<crate::System::Threading::Tasks::Task>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(38) fn Write_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) = "Write";
            inst fn _ctor_Stream0(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32_1(stream: __il::Gc<crate::System::IO::Stream>, bufferSize: i32) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
