use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ILayoutIgnorer")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ILayoutIgnorer", feature = "UnityEngine+UI+ILayoutIgnorer")]
    interface ILayoutIgnorer, contract = ILayoutIgnorer_Methods {
        methods {
            virtual(0) fn get_ignoreLayout() -> bool;
        }
    }
}
