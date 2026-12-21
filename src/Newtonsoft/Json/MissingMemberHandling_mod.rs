use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+MissingMemberHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "MissingMemberHandling")]
    enum MissingMemberHandling: i32 {
        Error = 1i32,
        Ignore = 0i32,
    }
}
