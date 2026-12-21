use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRandom")]
cordl_type! {
    #[il2cpp("", "IRandom", feature = "IRandom")]
    interface IRandom {
        methods {
            virtual(0) fn Sample() -> f64;
        }
    }
}
