use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataSetDateTime")]
cordl_type! {
    #[il2cpp("System.Data", "DataSetDateTime")]
    enum DataSetDateTime: i32 {
        Local = 1i32,
        Unspecified = 2i32,
        UnspecifiedLocal = 3i32,
        Utc = 4i32,
    }
}
