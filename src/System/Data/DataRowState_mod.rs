use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowState")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowState")]
    enum DataRowState: i32 {
        Added = 4i32,
        Deleted = 8i32,
        Detached = 1i32,
        Modified = 16i32,
        Unchanged = 2i32,
    }
}
