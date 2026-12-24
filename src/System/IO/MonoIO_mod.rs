use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MonoIO")]
cordl_type! {
    #[il2cpp("System.IO", "MonoIO", feature = "System+IO+MonoIO")]
    class MonoIO: __il::Il2CppObject {
        methods {
            static fn Cancel(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool;
            static fn Cancel_internal(handle: crate::System::IntPtr, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool;
            static fn Close(handle: crate::System::IntPtr, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool;
            static fn CreatePipe(read_handle: __il::ByRefMut<crate::System::IntPtr>, write_handle: __il::ByRefMut<crate::System::IntPtr>, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool;
            static fn DumpHandles();
            static fn DuplicateHandle(source_process_handle: crate::System::IntPtr, source_handle: crate::System::IntPtr, target_process_handle: crate::System::IntPtr, target_handle: __il::ByRefMut<crate::System::IntPtr>, access: i32, inherit: i32, options: i32, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool;
            static fn GetCurrentDirectory(error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> __il::Gc<__il::Il2CppString>;
            static fn GetException_Il2CppString_MonoIOError1(path: __il::Gc<__il::Il2CppString>, error: crate::System::IO::MonoIOError) -> __il::Gc<crate::System::Exception> = "GetException";
            static fn GetException_MonoIOError0(error: crate::System::IO::MonoIOError) -> __il::Gc<crate::System::Exception> = "GetException";
            static fn GetFileType_IntPtr0(handle: crate::System::IntPtr, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> crate::System::IO::MonoFileType = "GetFileType";
            static fn GetFileType_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> crate::System::IO::MonoFileType = "GetFileType";
            static fn GetLength_IntPtr0(handle: crate::System::IntPtr, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i64 = "GetLength";
            static fn GetLength_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i64 = "GetLength";
            static fn Open_Il2CppObject0(filename: __il::Gc<__il::Il2CppObject>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, options: crate::System::IO::FileOptions, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> crate::System::IntPtr = "Open";
            static fn Open_Il2CppString1(filename: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare, options: crate::System::IO::FileOptions, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> crate::System::IntPtr = "Open";
            static fn Read_IntPtr0(handle: crate::System::IntPtr, dest: __il::Gc<__il::Il2CppArray<u8>>, dest_offset: i32, count: i32, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i32 = "Read";
            static fn Read_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, dest: __il::Gc<__il::Il2CppArray<u8>>, dest_offset: i32, count: i32, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i32 = "Read";
            static fn RemapPath(path: __il::Gc<__il::Il2CppString>, newPath: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Seek_IntPtr0(handle: crate::System::IntPtr, offset: i64, origin: crate::System::IO::SeekOrigin, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i64 = "Seek";
            static fn Seek_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, offset: i64, origin: crate::System::IO::SeekOrigin, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i64 = "Seek";
            static fn SetLength_IntPtr0(handle: crate::System::IntPtr, length: i64, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool = "SetLength";
            static fn SetLength_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, length: i64, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> bool = "SetLength";
            static fn Write_IntPtr0(handle: crate::System::IntPtr, src: __il::Gc<__il::Il2CppArray<u8>>, src_offset: i32, count: i32, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i32 = "Write";
            static fn Write_SafeHandle1(safeHandle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, src: __il::Gc<__il::Il2CppArray<u8>>, src_offset: i32, count: i32, error: __il::ByRefMut<crate::System::IO::MonoIOError>) -> i32 = "Write";
            static fn get_AltDirectorySeparatorChar() -> __il::Il2CppChar;
            static fn get_ConsoleError() -> crate::System::IntPtr;
            static fn get_ConsoleInput() -> crate::System::IntPtr;
            static fn get_ConsoleOutput() -> crate::System::IntPtr;
            static fn get_DirectorySeparatorChar() -> __il::Il2CppChar;
            static fn get_PathSeparator() -> __il::Il2CppChar;
            static fn get_VolumeSeparatorChar() -> __il::Il2CppChar;
        }
    }
}
