use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CallType")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CallType")]
    enum CallType: i32 {
        BeginInvoke = 1i32,
        EndInvoke = 2i32,
        OneWay = 3i32,
        Sync = 0i32,
    }
}
