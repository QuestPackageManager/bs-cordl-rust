use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRState")]
    enum EVRState: i32 {
        NotReady = 5i32,
        Off = 0i32,
        Ready = 3i32,
        Ready_Alert = 4i32,
        Ready_Alert_Low = 7i32,
        Searching = 1i32,
        Searching_Alert = 2i32,
        Standby = 6i32,
        Undefined = -1i32,
    }
}
