use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffer")]
cordl_type! {
    #[il2cpp("System", "Buffer", feature = "System+Buffer")]
    class Buffer: __il::Il2CppObject {
        methods {
            static fn BlockCopy(src: __il::Gc<crate::System::Array>, srcOffset: i32, dst: __il::Gc<crate::System::Array>, dstOffset: i32, count: i32);
            static fn ByteLength(array: __il::Gc<crate::System::Array>) -> i32;
            static fn IndexOfByte(src: __il::Gc<__il::Il2CppObject>, value: u8, index: i32, count: i32) -> i32;
            static fn InternalBlockCopy(src: __il::Gc<crate::System::Array>, srcOffsetBytes: i32, dst: __il::Gc<crate::System::Array>, dstOffsetBytes: i32, byteCount: i32) -> bool;
            static fn InternalMemcpy(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, count: i32);
            static fn Memcpy_Il2CppObject_i32_1(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, len: i32) = "Memcpy";
            static fn Memcpy_i32_Il2CppArray_i32_i32_0(pDest: __il::Gc<__il::Il2CppObject>, destIndex: i32, src: __il::Gc<__il::Il2CppArray<u8>>, srcIndex: i32, len: i32) = "Memcpy";
            static fn Memmove_ByRefMut_ByRefMut_u64_1<T>(destination: __il::ByRefMut<T>, source: __il::ByRefMut<T>, elementCount: u64) = "Memmove";
            static fn Memmove_Il2CppObject_Il2CppObject_u32_0(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, len: u32) = "Memmove";
            static fn MemoryCopy(source: __il::Gc<__il::Il2CppObject>, destination: __il::Gc<__il::Il2CppObject>, destinationSizeInBytes: i64, sourceBytesToCopy: i64);
            static fn ZeroMemory(src: __il::Gc<__il::Il2CppObject>, len: i64);
            static fn _ByteLength(array: __il::Gc<crate::System::Array>) -> i32;
            static fn memcpy1(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy2(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy4(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
        }
    }
}
