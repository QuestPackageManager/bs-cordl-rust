use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IReorderable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IReorderable", feature = "UnityEngine+UIElements+IReorderable")]
    interface IReorderable, contract = IReorderable_Methods {
        methods {
            virtual(0) fn get_enableReordering() -> bool;
            virtual(1) fn set_enableReordering(value: bool);
        }
    }
}
