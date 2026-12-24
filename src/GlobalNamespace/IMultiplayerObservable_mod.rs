use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerObservable")]
cordl_type! {
    #[il2cpp("", "IMultiplayerObservable", feature = "IMultiplayerObservable")]
    interface IMultiplayerObservable, contract = IMultiplayerObservable_Methods {
        methods {
            virtual(1) fn get_isFailed() -> bool;
            virtual(0) fn get_offsetSyncTime() -> i64;
        }
    }
}
