use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISyncStateDeltaSerializable_1")]
cordl_type! {
    #[il2cpp("", "ISyncStateDeltaSerializable`1", feature = "ISyncStateDeltaSerializable_1")]
    interface ISyncStateDeltaSerializable_1<T>, contract = ISyncStateDeltaSerializable_1_Methods {
        methods {
            virtual(0) fn get_baseId() -> crate::GlobalNamespace::SyncStateId;
            virtual(4) fn get_delta() -> T;
            virtual(2) fn get_timeOffsetMs() -> i32;
            virtual(1) fn set_baseId(value: crate::GlobalNamespace::SyncStateId);
            virtual(5) fn set_delta(value: T);
            virtual(3) fn set_timeOffsetMs(value: i32);
        }
    }
}
