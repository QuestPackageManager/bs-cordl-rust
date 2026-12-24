use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IMaskable")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IMaskable", feature = "UnityEngine+UI+IMaskable")]
    interface IMaskable, contract = IMaskable_Methods {
        methods {
            virtual(0) fn RecalculateMasking();
        }
    }
}
