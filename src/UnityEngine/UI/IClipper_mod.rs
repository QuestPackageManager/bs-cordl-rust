use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IClipper")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IClipper", feature = "UnityEngine+UI+IClipper")]
    interface IClipper, contract = IClipper_Methods {
        methods {
            virtual(0) fn PerformClipping();
        }
    }
}
