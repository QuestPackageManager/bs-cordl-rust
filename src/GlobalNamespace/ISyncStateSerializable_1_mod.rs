use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISyncStateSerializable_1")]
cordl_type! {
    #[il2cpp("", "ISyncStateSerializable`1", feature = "ISyncStateSerializable_1")]
    interface ISyncStateSerializable_1<T>, contract = ISyncStateSerializable_1_Methods {
        methods {
            virtual(0) fn get_id() -> crate::GlobalNamespace::SyncStateId;
            virtual(4) fn get_state() -> T;
            virtual(2) fn get_time() -> i64;
            virtual(1) fn set_id(value: crate::GlobalNamespace::SyncStateId);
            virtual(5) fn set_state(value: T);
            virtual(3) fn set_time(value: i64);
        }
    }
}
