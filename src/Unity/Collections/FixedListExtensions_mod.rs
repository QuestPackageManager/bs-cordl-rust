use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedListExtensions", feature = "Unity+Collections+FixedListExtensions")]
    class FixedListExtensions: __il::Il2CppObject {
        methods {
            static fn Sort_ByRefMut0<T>(list: __il::ByRefMut<crate::Unity::Collections::FixedList32Bytes_1<T>>) = "Sort";
            static fn Sort_ByRefMut2<T>(list: __il::ByRefMut<crate::Unity::Collections::FixedList64Bytes_1<T>>) = "Sort";
            static fn Sort_ByRefMut4<T>(list: __il::ByRefMut<crate::Unity::Collections::FixedList128Bytes_1<T>>) = "Sort";
            static fn Sort_ByRefMut6<T>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>) = "Sort";
            static fn Sort_ByRefMut8<T>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>) = "Sort";
            static fn Sort_U1<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList32Bytes_1<T>>, comp: U) = "Sort";
            static fn Sort_U3<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList64Bytes_1<T>>, comp: U) = "Sort";
            static fn Sort_U5<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList128Bytes_1<T>>, comp: U) = "Sort";
            static fn Sort_U7<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList512Bytes_1<T>>, comp: U) = "Sort";
            static fn Sort_U9<T, U>(list: __il::ByRefMut<crate::Unity::Collections::FixedList4096Bytes_1<T>>, comp: U) = "Sort";
        }
    }
}
