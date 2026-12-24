use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+Unsafe")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "Unsafe", feature = "System+Runtime+CompilerServices+Unsafe")]
    class Unsafe: __il::Il2CppObject {
        methods {
            static fn AddByteOffset_IntPtr0<T>(source: __il::ByRefMut<T>, byteOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T> = "AddByteOffset";
            static fn AddByteOffset_u64_1<T>(source: __il::ByRefMut<T>, byteOffset: u64) -> T as __il::ByRefMut<T> = "AddByteOffset";
            static fn Add_ByRefMut_IntPtr1<T>(source: __il::ByRefMut<T>, elementOffset: crate::System::IntPtr) -> T as __il::ByRefMut<T> = "Add";
            static fn Add_ByRefMut_i32_0<T>(source: __il::ByRefMut<T>, elementOffset: i32) -> T as __il::ByRefMut<T> = "Add";
            static fn Add_Il2CppObject_i32_2<T>(source: __il::Gc<__il::Il2CppObject>, elementOffset: i32) -> __il::Gc<__il::Il2CppObject> = "Add";
            static fn AreSame<T>(left: __il::ByRefMut<T>, right: __il::ByRefMut<T>) -> bool;
            static fn AsPointer<T>(value: __il::ByRefMut<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn AsRef_ByRef1<T>(source: __il::ByRef<T>) -> T as __il::ByRefMut<T> = "AsRef";
            static fn AsRef_Il2CppObject0<T>(source: __il::Gc<__il::Il2CppObject>) -> T as __il::ByRefMut<T> = "AsRef";
            static fn As_ByRefMut1<TFrom, TTo>(source: __il::ByRefMut<TFrom>) -> TTo as __il::ByRefMut<TTo> = "As";
            static fn As_Il2CppObject0<T>(o: __il::Gc<__il::Il2CppObject>) -> T = "As";
            static fn InitBlockUnaligned(startAddress: __il::ByRefMut<u8>, value: u8, byteCount: u32);
            static fn IsAddressLessThan<T>(left: __il::ByRefMut<T>, right: __il::ByRefMut<T>) -> bool;
            static fn Read<T>(source: __il::Gc<__il::Il2CppObject>) -> T;
            static fn ReadUnaligned<T>(source: __il::ByRefMut<u8>) -> T;
            static fn SizeOf<T>() -> i32;
            static fn WriteUnaligned<T>(destination: __il::ByRefMut<u8>, value: T);
        }
    }
}
