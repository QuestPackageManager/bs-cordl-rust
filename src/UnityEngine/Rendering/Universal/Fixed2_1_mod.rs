use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Fixed2_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Fixed2`1", feature = "UnityEngine+Rendering+Universal+Fixed2_1")]
    struct Fixed2_1<T> {
        fields {
            pub item1: T,
            pub item2: T,
        }
        methods {
            static fn CheckRange(index: i32);
            inst fn _ctor_T0(item1: T) = ".ctor";
            inst fn _ctor_T1(item1: T, item2: T) = ".ctor";
            inst fn get_Item(index: i32) -> T;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
