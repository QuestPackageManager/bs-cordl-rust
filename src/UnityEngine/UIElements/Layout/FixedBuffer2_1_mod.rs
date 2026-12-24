use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+FixedBuffer2_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "FixedBuffer2`1", feature = "UnityEngine+UIElements+Layout+FixedBuffer2_1")]
    struct FixedBuffer2_1<T> {
        fields {
            pub __0: T,
            pub __1: T,
        }
        methods {
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
        }
    }
}
