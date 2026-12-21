use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+NewLineHandling")]
cordl_type! {
    #[il2cpp("System.Xml", "NewLineHandling")]
    enum NewLineHandling: i32 {
        Entitize = 1i32,
        None = 2i32,
        Replace = 0i32,
    }
}
