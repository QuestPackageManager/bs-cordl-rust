use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CryptoStream")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CryptoStream", feature = "System+Security+Cryptography+CryptoStream")]
    class CryptoStream: crate::System::IO::Stream {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _transform: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>,
            pub _transformMode: crate::System::Security::Cryptography::CryptoStreamMode,
            pub _inputBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _inputBufferIndex: i32,
            pub _inputBlockSize: i32,
            pub _outputBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _outputBufferIndex: i32,
            pub _outputBlockSize: i32,
            pub _canRead: bool,
            pub _canWrite: bool,
            pub _finalBlockTransformed: bool,
            pub _lazyAsyncActiveSemaphore: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _leaveOpen: bool,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckReadArguments(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn CheckWriteArguments(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn Clear();
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FlushFinalBlock();
            inst fn InitializeBuffer();
            ctor fn New_Stream_ICryptoTransform_CryptoStreamMode0(stream: __il::Gc<crate::System::IO::Stream>, transform: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>, mode: crate::System::Security::Cryptography::CryptoStreamMode);
            ctor fn New__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, transform: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>, mode: crate::System::Security::Cryptography::CryptoStreamMode, leaveOpen: bool);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn ReadAsyncCore(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken, useAsync: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn ReadAsyncInternal(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(37) fn ReadByte() -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteAsyncCore(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken, useAsync: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WriteAsyncInternal(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(40) fn WriteByte(value: u8);
            inst fn _ctor_Stream_ICryptoTransform_CryptoStreamMode0(stream: __il::Gc<crate::System::IO::Stream>, transform: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>, mode: crate::System::Security::Cryptography::CryptoStreamMode) = ".ctor";
            inst fn _ctor__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, transform: __il::Gc<crate::System::Security::Cryptography::ICryptoTransform>, mode: crate::System::Security::Cryptography::CryptoStreamMode, leaveOpen: bool) = ".ctor";
            inst fn get_AsyncActiveSemaphore() -> __il::Gc<crate::System::Threading::SemaphoreSlim>;
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_HasFlushedFinalBlock() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
