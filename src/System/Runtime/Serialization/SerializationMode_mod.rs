use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationMode")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationMode")]
    enum SerializationMode: i32 {
        SharedContract = 0i32,
        SharedType = 1i32,
    }
}
