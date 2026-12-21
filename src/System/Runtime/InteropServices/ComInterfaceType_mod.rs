use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ComInterfaceType")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ComInterfaceType")]
    enum ComInterfaceType: i32 {
        InterfaceIsDual = 0i32,
        InterfaceIsIDispatch = 2i32,
        InterfaceIsIInspectable = 3i32,
        InterfaceIsIUnknown = 1i32,
    }
}
