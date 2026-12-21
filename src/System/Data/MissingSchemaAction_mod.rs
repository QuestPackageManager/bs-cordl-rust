use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+MissingSchemaAction")]
cordl_type! {
    #[il2cpp("System.Data", "MissingSchemaAction")]
    enum MissingSchemaAction: i32 {
        Add = 1i32,
        AddWithKey = 4i32,
        Error = 3i32,
        Ignore = 2i32,
    }
}
