use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+PreserveReferencesHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "PreserveReferencesHandling")]
    enum PreserveReferencesHandling: i32 {
        All = 3i32,
        Arrays = 2i32,
        None = 0i32,
        Objects = 1i32,
    }
}
