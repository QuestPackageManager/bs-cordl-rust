use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+FixedBuffer4_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "FixedBuffer4`1", feature = "UnityEngine+UIElements+Layout+FixedBuffer4_1")]
    struct FixedBuffer4_1<T> {
        fields {
            pub __0: T,
            pub __1: T,
            pub __2: T,
            pub __3: T,
        }
        consts {
            Length: i32 = 4i32;
        }
        methods {
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
        }
    }
}
