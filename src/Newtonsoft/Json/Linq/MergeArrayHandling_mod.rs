use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+MergeArrayHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "MergeArrayHandling")]
    enum MergeArrayHandling: i32 {
        Concat = 0i32,
        Merge = 3i32,
        Replace = 2i32,
        Union = 1i32,
    }
}
