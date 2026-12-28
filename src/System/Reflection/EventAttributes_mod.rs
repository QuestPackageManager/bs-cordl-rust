use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+EventAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "EventAttributes")]
    enum EventAttributes: i32 {
        None = 0i32,
        SpecialName = 512i32,
        RTSpecialName = 1024i32,
        ;
        ReservedMask = RTSpecialName,
    }
}
