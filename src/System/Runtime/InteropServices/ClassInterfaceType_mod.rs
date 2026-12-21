use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ClassInterfaceType")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ClassInterfaceType")]
    enum ClassInterfaceType: i32 {
        AutoDispatch = 1i32,
        AutoDual = 2i32,
        None = 0i32,
    }
}
