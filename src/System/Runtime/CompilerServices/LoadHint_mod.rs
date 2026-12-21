use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+LoadHint")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "LoadHint")]
    enum LoadHint: i32 {
        Always = 1i32,
        Default = 0i32,
        Sometimes = 2i32,
    }
}
