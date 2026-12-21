use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+ConnectionChangeType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "ConnectionChangeType")]
    enum ConnectionChangeType: u32 {
        ConfigChange = 2u32,
        Connected = 0u32,
        Disconnected = 1u32,
    }
}
