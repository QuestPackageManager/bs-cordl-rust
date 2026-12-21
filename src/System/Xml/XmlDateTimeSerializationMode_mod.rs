use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDateTimeSerializationMode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDateTimeSerializationMode")]
    enum XmlDateTimeSerializationMode: i32 {
        Local = 0i32,
        RoundtripKind = 3i32,
        Unspecified = 2i32,
        Utc = 1i32,
    }
}
