use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileStream")]
cordl_type! {
    #[il2cpp("System.IO", "FileStream", feature = "System+IO+FileStream")]
    class FileStream: crate::System::IO::Stream {
        fields {
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub safeHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeFileHandle>,
            pub isExposed: bool,
            pub append_startpos: i64,
            pub access: crate::System::IO::FileAccess,
            pub owner: bool,
            pub _cordl_async: bool,
            pub canseek: bool,
            pub anonymous: bool,
            pub buf_dirty: bool,
            pub buf_size: i32,
            pub buf_length: i32,
            pub buf_offset: i32,
            pub buf_start: i64,
        }
        types {
            #[cfg(feature = "System+IO+FileStream+ReadDelegate")]
            pub ReadDelegate = crate::System::IO::FileStream_ReadDelegate;
            #[cfg(feature = "System+IO+FileStream+WriteDelegate")]
            pub WriteDelegate = crate::System::IO::FileStream_WriteDelegate;
        }
        methods {
            virtual(25) fn BeginRead(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, numBytes: i32, userCallback: __il::Gc<crate::System::AsyncCallback>, stateObject: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, numBytes: i32, userCallback: __il::Gc<crate::System::AsyncCallback>, stateObject: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn ExposeHandle();
            virtual(1) fn Finalize();
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FlushBuffer();
            inst fn FlushBufferIfDirty();
            inst fn GetSecureFileName_Il2CppString0(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetSecureFileName";
            inst fn GetSecureFileName__cordl_bool1(filename: __il::Gc<__il::Il2CppString>, full: bool) -> __il::Gc<__il::Il2CppString> = "GetSecureFileName";
            inst fn Init(safeHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeFileHandle>, access: crate::System::IO::FileAccess, ownsHandle: bool, bufferSize: i32, isAsync: bool, isConsoleWrapper: bool);
            inst fn InitBuffer(_cordl_size: i32, isZeroSize: bool);
            ctor fn New_Il2CppString_FileMode_FileAccess2(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare3(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare_i32_4(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare_i32_FileOptions6(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, options: crate::System::IO::FileOptions);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool5(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, useAsync: bool);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool_FileOptions8(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, anonymous: bool, options: crate::System::IO::FileOptions);
            ctor fn New_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool__cordl_bool7(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, isAsync: bool, anonymous: bool);
            ctor fn New_IntPtr_FileAccess__cordl_bool_i32_0(handle: crate::System::IntPtr, access: crate::System::IO::FileAccess, ownsHandle: bool, bufferSize: i32);
            ctor fn New_IntPtr_FileAccess__cordl_bool_i32__cordl_bool__cordl_bool1(handle: crate::System::IntPtr, access: crate::System::IO::FileAccess, ownsHandle: bool, bufferSize: i32, isAsync: bool, isConsoleWrapper: bool);
            virtual(35) fn Read(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadData(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadInternal(dest: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadSegment(dest: __il::Gc<__il::Il2CppArray<u8>>, dest_offset: i32, count: i32) -> i32;
            inst fn RefillBuffer();
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(40) fn WriteByte(value: u8);
            inst fn WriteInternal(src: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn WriteSegment(src: __il::Gc<__il::Il2CppArray<u8>>, src_offset: i32, count: i32) -> i32;
            inst fn _ctor_Il2CppString_FileMode_FileAccess2(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare3(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare_i32_4(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare_i32_FileOptions6(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, options: crate::System::IO::FileOptions) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool5(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, useAsync: bool) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool_FileOptions8(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, anonymous: bool, options: crate::System::IO::FileOptions) = ".ctor";
            inst fn _ctor_Il2CppString_FileMode_FileAccess_FileShare_i32__cordl_bool__cordl_bool7(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, bufferSize: i32, isAsync: bool, anonymous: bool) = ".ctor";
            inst fn _ctor_IntPtr_FileAccess__cordl_bool_i32_0(handle: crate::System::IntPtr, access: crate::System::IO::FileAccess, ownsHandle: bool, bufferSize: i32) = ".ctor";
            inst fn _ctor_IntPtr_FileAccess__cordl_bool_i32__cordl_bool__cordl_bool1(handle: crate::System::IntPtr, access: crate::System::IO::FileAccess, ownsHandle: bool, bufferSize: i32, isAsync: bool, isConsoleWrapper: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(42) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_Position() -> i64;
            virtual(43) fn get_SafeFileHandle() -> __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeFileHandle>;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+FileStream+ReadDelegate")]
cordl_type! {
    #[il2cpp("System.IO", "FileStream/ReadDelegate", feature = "System+IO+FileStream+ReadDelegate")]
    class FileStream_ReadDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+FileStream+WriteDelegate")]
cordl_type! {
    #[il2cpp("System.IO", "FileStream/WriteDelegate", feature = "System+IO+FileStream+WriteDelegate")]
    class FileStream_WriteDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
