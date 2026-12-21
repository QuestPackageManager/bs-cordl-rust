use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+LinkedPoolItem_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "LinkedPoolItem`1", feature = "UnityEngine+UIElements+UIR+LinkedPoolItem_1")]
    class LinkedPoolItem_1<T>: __il::Il2CppObject {
        fields {
            pub poolNext: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
