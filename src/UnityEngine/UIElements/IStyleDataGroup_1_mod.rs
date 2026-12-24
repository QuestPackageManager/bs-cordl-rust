use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IStyleDataGroup_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IStyleDataGroup`1", feature = "UnityEngine+UIElements+IStyleDataGroup_1")]
    interface IStyleDataGroup_1<T>, contract = IStyleDataGroup_1_Methods {
        methods {
            virtual(0) fn Copy() -> T;
            virtual(1) fn CopyFrom(other: __il::ByRefMut<T>);
        }
    }
}
