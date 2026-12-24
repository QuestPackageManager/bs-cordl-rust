use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IComponentRefresher")]
cordl_type! {
    #[il2cpp("", "IComponentRefresher", feature = "IComponentRefresher")]
    interface IComponentRefresher, contract = IComponentRefresher_Methods {
        methods {
            virtual(0) fn __Refresh();
        }
    }
}
