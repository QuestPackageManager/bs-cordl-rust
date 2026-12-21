use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SerializationFormat")]
cordl_type! {
    #[il2cpp("System.Data", "SerializationFormat")]
    enum SerializationFormat: i32 {
        Binary = 1i32,
        Xml = 0i32,
    }
}
