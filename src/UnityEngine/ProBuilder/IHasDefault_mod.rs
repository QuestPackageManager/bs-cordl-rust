use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+IHasDefault")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "IHasDefault", feature = "UnityEngine+ProBuilder+IHasDefault")]
    interface IHasDefault, contract = IHasDefault_Methods {
        methods {
            virtual(0) fn SetDefaultValues();
        }
    }
}
