use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDataSourceViewHashProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDataSourceViewHashProvider", feature = "UnityEngine+UIElements+IDataSourceViewHashProvider")]
    interface IDataSourceViewHashProvider, contract = IDataSourceViewHashProvider_Methods {
        methods {
            virtual(0) fn GetViewHashCode() -> i64;
        }
    }
}
