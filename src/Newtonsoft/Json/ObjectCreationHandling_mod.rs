use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+ObjectCreationHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "ObjectCreationHandling")]
    enum ObjectCreationHandling: i32 {
        Auto = 0i32,
        Replace = 2i32,
        Reuse = 1i32,
    }
}
