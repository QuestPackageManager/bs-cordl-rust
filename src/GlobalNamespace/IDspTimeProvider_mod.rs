use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IDspTimeProvider")]
cordl_type! {
    #[il2cpp("", "IDspTimeProvider", feature = "IDspTimeProvider")]
    interface IDspTimeProvider {
        methods {
            virtual(0) fn get_dspTime() -> f64;
        }
    }
}
