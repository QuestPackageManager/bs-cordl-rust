use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+UnmanagedMemoryStream")]
cordl_type! {
    #[il2cpp("System.IO", "UnmanagedMemoryStream", feature = "System+IO+UnmanagedMemoryStream")]
    class UnmanagedMemoryStream: crate::System::IO::Stream {
        fields {
            pub _buffer: __il::Gc<crate::System::Runtime::InteropServices::SafeBuffer>,
            pub _mem: __il::Gc<__il::Il2CppObject>,
            pub _length: i64,
            pub _capacity: i64,
            pub _position: i64,
            pub _offset: i64,
            pub _access: crate::System::IO::FileAccess,
            pub _isOpen: bool,
            pub _lastReadTask: __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>,
        }
        methods {
            virtual(22) fn Dispose(disposing: bool);
            inst fn EnsureNotClosed();
            inst fn EnsureReadable();
            inst fn EnsureWriteable();
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Initialize(pointer: __il::Gc<__il::Il2CppObject>, length: i64, capacity: i64, access: crate::System::IO::FileAccess);
            ctor fn New_0();
            ctor fn New_Il2CppObject_i64_1(pointer: __il::Gc<__il::Il2CppObject>, length: i64);
            ctor fn New_Il2CppObject_i64_i64_FileAccess2(pointer: __il::Gc<__il::Il2CppObject>, length: i64, capacity: i64, access: crate::System::IO::FileAccess);
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken1(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadCore(buffer: crate::System::Span_1<u8>) -> i32;
            virtual(35) fn Read_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(buffer: crate::System::Span_1<u8>) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, loc: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken1(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(40) fn WriteByte(value: u8);
            inst fn WriteCore(buffer: crate::System::ReadOnlySpan_1<u8>);
            virtual(38) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject_i64_1(pointer: __il::Gc<__il::Il2CppObject>, length: i64) = ".ctor";
            inst fn _ctor_Il2CppObject_i64_i64_FileAccess2(pointer: __il::Gc<__il::Il2CppObject>, length: i64, capacity: i64, access: crate::System::IO::FileAccess) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            inst fn get_PositionPointer() -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
