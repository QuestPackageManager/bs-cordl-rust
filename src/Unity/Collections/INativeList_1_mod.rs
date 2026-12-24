use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+INativeList_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "INativeList`1", feature = "Unity+Collections+INativeList_1")]
    interface INativeList_1<T>, contract = INativeList_1_Methods {
        implements {
            crate::Unity::Collections::IIndexable_1<T>,
        }
        methods {
            virtual(5) fn Clear();
            virtual(0) fn get_Capacity() -> i32;
            virtual(2) fn get_IsEmpty() -> bool;
            virtual(3) fn get_Item(index: i32) -> T;
            virtual(1) fn set_Capacity(value: i32);
            virtual(4) fn set_Item(index: i32, value: T);
        }
    }
}
