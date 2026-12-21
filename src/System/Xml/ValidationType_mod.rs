use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ValidationType")]
cordl_type! {
    #[il2cpp("System.Xml", "ValidationType")]
    enum ValidationType: i32 {
        Auto = 1i32,
        DTD = 2i32,
        None = 0i32,
        Schema = 4i32,
        XDR = 3i32,
    }
}
