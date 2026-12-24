use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeUtilityExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeUtilityExtensions", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtilityExtensions")]
    class UnsafeUtilityExtensions: __il::Il2CppObject {
        methods {
            static fn AddressOf<T>(value: __il::ByRef<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn AsRef<T>(value: __il::ByRef<T>) -> T as __il::ByRefMut<T>;
            static fn CheckIndexRange(index: i32, capacity: i32);
            static fn CheckMemSwapOverlap(dst: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i64);
            static fn MemSwap(ptr: __il::Gc<__il::Il2CppObject>, otherPtr: __il::Gc<__il::Il2CppObject>, _cordl_size: i64);
            static fn ReadArrayElementBoundsChecked<T>(source: __il::Gc<__il::Il2CppObject>, index: i32, capacity: i32) -> T;
            static fn WriteArrayElementBoundsChecked<T>(destination: __il::Gc<__il::Il2CppObject>, index: i32, value: T, capacity: i32);
        }
    }
}
