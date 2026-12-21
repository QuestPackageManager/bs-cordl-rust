use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+PropertyAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "PropertyAttributes")]
    enum PropertyAttributes: i32 {
        HasDefault = 4096i32,
        None = 0i32,
        RTSpecialName = 1024i32,
        Reserved2 = 8192i32,
        Reserved3 = 16384i32,
        Reserved4 = 32768i32,
        ReservedMask = 62464i32,
        SpecialName = 512i32,
    }
}
