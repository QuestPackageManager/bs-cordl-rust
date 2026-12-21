use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataViewRowState")]
cordl_type! {
    #[il2cpp("System.Data", "DataViewRowState")]
    enum DataViewRowState: i32 {
        Added = 4i32,
        CurrentRows = 22i32,
        Deleted = 8i32,
        ModifiedCurrent = 16i32,
        ModifiedOriginal = 32i32,
        None = 0i32,
        OriginalRows = 42i32,
        Unchanged = 2i32,
    }
}
