use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowVersion")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowVersion")]
    enum DataRowVersion: i32 {
        Current = 512i32,
        Default = 1536i32,
        Original = 256i32,
        Proposed = 1024i32,
    }
}
