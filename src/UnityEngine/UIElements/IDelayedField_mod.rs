use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDelayedField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDelayedField", feature = "UnityEngine+UIElements+IDelayedField")]
    interface IDelayedField, contract = IDelayedField_Methods {
        methods {
            virtual(0) fn get_isDelayed() -> bool;
        }
    }
}
