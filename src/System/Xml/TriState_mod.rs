use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+TriState")]
cordl_type! {
    #[il2cpp("System.Xml", "TriState")]
    enum TriState: i32 {
        False = 0i32,
        True = 1i32,
        Unknown = -1i32,
    }
}
