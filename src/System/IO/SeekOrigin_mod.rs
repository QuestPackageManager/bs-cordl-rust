use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+SeekOrigin")]
cordl_type! {
    #[il2cpp("System.IO", "SeekOrigin")]
    enum SeekOrigin: i32 {
        Begin = 0i32,
        Current = 1i32,
        End = 2i32,
    }
}
