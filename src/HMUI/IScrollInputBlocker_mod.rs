use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IScrollInputBlocker")]
cordl_type! {
    #[il2cpp("HMUI", "IScrollInputBlocker", feature = "HMUI+IScrollInputBlocker")]
    interface IScrollInputBlocker, contract = IScrollInputBlocker_Methods {
        methods {
            virtual(0) fn get_isScrollInputBlocked() -> bool;
        }
    }
}
