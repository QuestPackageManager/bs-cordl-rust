use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+ProcessWindowStyle")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "ProcessWindowStyle")]
    enum ProcessWindowStyle: i32 {
        Hidden = 1i32,
        Maximized = 3i32,
        Minimized = 2i32,
        Normal = 0i32,
    }
}
