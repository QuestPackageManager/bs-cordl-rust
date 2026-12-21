use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+MappingType")]
cordl_type! {
    #[il2cpp("System.Data", "MappingType")]
    enum MappingType: i32 {
        Attribute = 2i32,
        Element = 1i32,
        Hidden = 4i32,
        SimpleContent = 3i32,
    }
}
