use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+ITimeProvider")]
cordl_type! {
    #[il2cpp("BGNet.Core", "ITimeProvider", feature = "BGNet+Core+ITimeProvider")]
    interface ITimeProvider, contract = ITimeProvider_Methods {
        methods {
            virtual(1) fn GetTicks() -> i64;
            virtual(0) fn GetTimeMs() -> i64;
        }
    }
}
