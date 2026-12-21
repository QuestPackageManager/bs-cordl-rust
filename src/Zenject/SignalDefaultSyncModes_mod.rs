use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalDefaultSyncModes")]
cordl_type! {
    #[il2cpp("Zenject", "SignalDefaultSyncModes")]
    enum SignalDefaultSyncModes: i32 {
        Asynchronous = 1i32,
        Synchronous = 0i32,
    }
}
