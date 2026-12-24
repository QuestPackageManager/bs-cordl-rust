use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+FixedBuffer9_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "FixedBuffer9`1", feature = "UnityEngine+UIElements+Layout+FixedBuffer9_1")]
    struct FixedBuffer9_1<T> {
        fields {
            pub __0: T,
            pub __1: T,
            pub __2: T,
            pub __3: T,
            pub __4: T,
            pub __5: T,
            pub __6: T,
            pub __7: T,
            pub __8: T,
        }
        methods {
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
        }
    }
}
