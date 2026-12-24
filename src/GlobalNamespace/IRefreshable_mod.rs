use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRefreshable")]
cordl_type! {
    #[il2cpp("", "IRefreshable", feature = "IRefreshable")]
    interface IRefreshable, contract = IRefreshable_Methods {
        methods {
            virtual(0) fn Refresh();
        }
    }
}
