use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+SchemaTypes")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "SchemaTypes")]
    enum SchemaTypes: i32 {
        Array = 3i32,
        Class = 4i32,
        Enum = 2i32,
        NotSet = 0i32,
        Primitive = 1i32,
        Void = 7i32,
        XmlNode = 6i32,
        XmlSerializable = 5i32,
    }
}
