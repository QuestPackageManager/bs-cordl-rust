use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+TypeNameHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "TypeNameHandling")]
    enum TypeNameHandling: i32 {
        All = 3i32,
        Arrays = 2i32,
        Auto = 4i32,
        None = 0i32,
        Objects = 1i32,
    }
}
