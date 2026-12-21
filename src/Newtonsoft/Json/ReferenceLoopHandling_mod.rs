use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+ReferenceLoopHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "ReferenceLoopHandling")]
    enum ReferenceLoopHandling: i32 {
        Error = 0i32,
        Ignore = 1i32,
        Serialize = 2i32,
    }
}
