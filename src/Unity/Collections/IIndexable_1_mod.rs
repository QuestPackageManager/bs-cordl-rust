use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+IIndexable_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "IIndexable`1", feature = "Unity+Collections+IIndexable_1")]
    interface IIndexable_1<T>, contract = IIndexable_1_Methods {
        methods {
            virtual(2) fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            virtual(0) fn get_Length() -> i32;
            virtual(1) fn set_Length(value: i32);
        }
    }
}
