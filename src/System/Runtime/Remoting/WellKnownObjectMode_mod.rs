use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+WellKnownObjectMode")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "WellKnownObjectMode")]
    enum WellKnownObjectMode: i32 {
        SingleCall = 2i32,
        Singleton = 1i32,
    }
}
