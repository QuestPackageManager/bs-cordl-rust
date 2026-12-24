use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ITimeProvider")]
cordl_type! {
    #[il2cpp("", "ITimeProvider", feature = "ITimeProvider")]
    interface ITimeProvider, contract = ITimeProvider_Methods {
        methods {
            virtual(0) fn get_time() -> i64;
        }
    }
}
