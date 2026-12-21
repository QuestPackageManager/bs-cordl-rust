use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowAction")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowAction")]
    enum DataRowAction: i32 {
        Add = 16i32,
        Change = 2i32,
        ChangeCurrentAndOriginal = 64i32,
        ChangeOriginal = 32i32,
        Commit = 8i32,
        Delete = 1i32,
        Nothing = 0i32,
        Rollback = 4i32,
    }
}
