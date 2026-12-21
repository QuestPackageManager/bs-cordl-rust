use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+SerializationFormat")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "SerializationFormat")]
    enum SerializationFormat: i32 {
        Encoded = 0i32,
        Literal = 1i32,
    }
}
