use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList512BytesExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList512BytesExtensions", feature = "Unity+Collections+FixedList512BytesExtensions")]
    class FixedList512BytesExtensions: __il::Il2CppObject {
        methods {
            static fn Contains<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>, value: U) -> bool;
            static fn IndexOf<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>, value: U) -> i32;
            static fn Remove<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>, value: U) -> bool;
            static fn RemoveSwapBack<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>, value: U) -> bool;
        }
    }
}
