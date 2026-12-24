use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+IValueAnimationUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "IValueAnimationUpdate", feature = "UnityEngine+UIElements+Experimental+IValueAnimationUpdate")]
    interface IValueAnimationUpdate, contract = IValueAnimationUpdate_Methods {
        methods {
            virtual(0) fn Tick(currentTimeMs: i64);
        }
    }
}
