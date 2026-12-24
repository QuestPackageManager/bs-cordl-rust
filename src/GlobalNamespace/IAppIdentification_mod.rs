use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAppIdentification")]
cordl_type! {
    #[il2cpp("", "IAppIdentification", feature = "IAppIdentification")]
    interface IAppIdentification, contract = IAppIdentification_Methods {
        methods {
            virtual(0) fn get_appId() -> u64;
            virtual(1) fn get_graphAppId() -> u64;
        }
    }
}
