use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Unsafe")]
cordl_type! {
    #[il2cpp("Unity.Burst", "Unsafe", feature = "Unity+Burst+Unsafe")]
    class Unsafe: __il::Il2CppObject {
        methods {
            static fn AddByteOffset<T>(source: __il::ByRefMut<T>, byteOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T>;
            static fn Add_ByRefMut_IntPtr2<T>(source: __il::ByRefMut<T>, elementOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T> = "Add";
            static fn Add_ByRefMut_i32_0<T>(source: __il::ByRefMut<T>, elementOffset: i32) -> T as __il::ByRefMut<T> = "Add";
            static fn Add_Il2CppObject_i32_1<T>(source: __il::Gc<__il::Il2CppObject>, elementOffset: i32) -> __il::Gc<__il::Il2CppObject> = "Add";
            static fn AreSame<T>(left: __il::ByRefMut<T>, right: __il::ByRefMut<T>) -> bool;
            static fn AsPointer<T>(value: __il::ByRefMut<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn AsRef_ByRefMut1<T>(source: __il::ByRefMut<T>) -> T as __il::ByRefMut<T> = "AsRef";
            static fn AsRef_Il2CppObject0<T>(source: __il::Gc<__il::Il2CppObject>) -> T as __il::ByRefMut<T> = "AsRef";
            static fn As_ByRefMut1<TFrom, TTo>(source: __il::ByRefMut<TFrom>) -> TTo as __il::ByRefMut<TTo> = "As";
            static fn As_Il2CppObject0<T>(o: __il::Gc<__il::Il2CppObject>) -> T = "As";
            static fn ByteOffset<T>(origin: __il::ByRefMut<T>, target: __il::ByRefMut<T>) -> crate::System::IntPtr;
            static fn CopyBlockUnaligned_ByRefMut_ByRefMut1(destination: __il::ByRefMut<u8>, source: __il::ByRefMut<u8>, byteCount: u32) = "CopyBlockUnaligned";
            static fn CopyBlockUnaligned_Il2CppObject_Il2CppObject0(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, byteCount: u32) = "CopyBlockUnaligned";
            static fn CopyBlock_ByRefMut_ByRefMut1(destination: __il::ByRefMut<u8>, source: __il::ByRefMut<u8>, byteCount: u32) = "CopyBlock";
            static fn CopyBlock_Il2CppObject_Il2CppObject0(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, byteCount: u32) = "CopyBlock";
            static fn Copy_ByRefMut_Il2CppObject1<T>(destination: __il::ByRefMut<T>, source: __il::Gc<__il::Il2CppObject>) = "Copy";
            static fn Copy_Il2CppObject_ByRefMut0<T>(destination: __il::Gc<__il::Il2CppObject>, source: __il::ByRefMut<T>) = "Copy";
            static fn InitBlockUnaligned_ByRefMut1(startAddress: __il::ByRefMut<u8>, value: u8, byteCount: u32) = "InitBlockUnaligned";
            static fn InitBlockUnaligned_Il2CppObject0(startAddress: __il::Gc<__il::Il2CppObject>, value: u8, byteCount: u32) = "InitBlockUnaligned";
            static fn InitBlock_ByRefMut1(startAddress: __il::ByRefMut<u8>, value: u8, byteCount: u32) = "InitBlock";
            static fn InitBlock_Il2CppObject0(startAddress: __il::Gc<__il::Il2CppObject>, value: u8, byteCount: u32) = "InitBlock";
            static fn IsAddressGreaterThan<T>(left: __il::ByRefMut<T>, right: __il::ByRefMut<T>) -> bool;
            static fn IsAddressLessThan<T>(left: __il::ByRefMut<T>, right: __il::ByRefMut<T>) -> bool;
            static fn Read<T>(source: __il::Gc<__il::Il2CppObject>) -> T;
            static fn ReadUnaligned_ByRefMut1<T>(source: __il::ByRefMut<u8>) -> T = "ReadUnaligned";
            static fn ReadUnaligned_Il2CppObject0<T>(source: __il::Gc<__il::Il2CppObject>) -> T = "ReadUnaligned";
            static fn SizeOf<T>() -> i32;
            static fn SubtractByteOffset<T>(source: __il::ByRefMut<T>, byteOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T>;
            static fn Subtract_ByRefMut_IntPtr2<T>(source: __il::ByRefMut<T>, elementOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T> = "Subtract";
            static fn Subtract_ByRefMut_i32_0<T>(source: __il::ByRefMut<T>, elementOffset: i32) -> T as __il::ByRefMut<T> = "Subtract";
            static fn Subtract_Il2CppObject_i32_1<T>(source: __il::Gc<__il::Il2CppObject>, elementOffset: i32) -> __il::Gc<__il::Il2CppObject> = "Subtract";
            static fn Unbox<T>(_cordl_box: __il::Gc<__il::Il2CppObject>) -> T as __il::ByRefMut<T>;
            static fn Write<T>(destination: __il::Gc<__il::Il2CppObject>, value: T);
            static fn WriteUnaligned_ByRefMut1<T>(destination: __il::ByRefMut<u8>, value: T) = "WriteUnaligned";
            static fn WriteUnaligned_Il2CppObject0<T>(destination: __il::Gc<__il::Il2CppObject>, value: T) = "WriteUnaligned";
        }
    }
}
