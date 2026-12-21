use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MemoryStream")]
cordl_type! {
    #[il2cpp("System.IO", "MemoryStream", feature = "System+IO+MemoryStream")]
    class MemoryStream: crate::System::IO::Stream {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _origin: i32,
            pub _position: i32,
            pub _length: i32,
            pub _capacity: i32,
            pub _expandable: bool,
            pub _writable: bool,
            pub _exposable: bool,
            pub _isOpen: bool,
            pub _lastReadTask: __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>,
        }
        methods {
            virtual(20) fn CopyTo(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
            virtual(19) fn CopyToAsync(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(22) fn Dispose(disposing: bool);
            inst fn EnsureCapacity(value: i32) -> bool;
            inst fn EnsureNotClosed();
            inst fn EnsureWriteable();
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(42) fn GetBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InternalEmulateRead(count: i32) -> i32;
            inst fn InternalGetBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InternalGetPosition() -> i32;
            inst fn InternalReadInt32() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppArray2(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray__cordl_bool3(buffer: __il::Gc<__il::Il2CppArray<u8>>, writable: bool);
            ctor fn New_Il2CppArray_i32_i32_4(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            ctor fn New_Il2CppArray_i32_i32__cordl_bool5(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, writable: bool);
            ctor fn New_Il2CppArray_i32_i32__cordl_bool__cordl_bool6(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, writable: bool, publiclyVisible: bool);
            ctor fn New_i32_1(capacity: i32);
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken1(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            virtual(35) fn Read_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(buffer: crate::System::Span_1<u8>) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, loc: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(45) fn ToArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken1(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(40) fn WriteByte(value: u8);
            virtual(46) fn WriteTo(stream: __il::Gc<crate::System::IO::Stream>);
            virtual(38) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray2(buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool3(buffer: __il::Gc<__il::Il2CppArray<u8>>, writable: bool) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_4(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32__cordl_bool5(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, writable: bool) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32__cordl_bool__cordl_bool6(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, writable: bool, publiclyVisible: bool) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(43) fn get_Capacity() -> i32;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(44) fn set_Capacity(value: i32);
            virtual(14) fn set_Position(value: i64);
        }
    }
}
