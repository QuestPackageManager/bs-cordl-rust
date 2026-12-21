use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList4096BytesExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList4096BytesExtensions", feature = "Unity+Collections+FixedList4096BytesExtensions")]
    class FixedList4096BytesExtensions: __il::Il2CppObject {
        methods {
            static fn Contains<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>, value: U) -> bool;
            static fn IndexOf<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>, value: U) -> i32;
            static fn Remove<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>, value: U) -> bool;
            static fn RemoveSwapBack<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>, value: U) -> bool;
        }
    }
}
