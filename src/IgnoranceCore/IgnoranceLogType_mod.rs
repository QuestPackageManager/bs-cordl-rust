use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceLogType")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceLogType")]
    enum IgnoranceLogType: i32 {
        Quiet = 0i32,
        Standard = 1i32,
        Verbose = 2i32,
    }
}
