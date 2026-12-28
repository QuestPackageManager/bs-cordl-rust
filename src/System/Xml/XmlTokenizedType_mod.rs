use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlTokenizedType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlTokenizedType")]
    enum XmlTokenizedType: i32 {
        CDATA = 0i32,
        _cordl_ID = 1i32 => "ID",
        IDREF = 2i32,
        IDREFS = 3i32,
        ENTITY = 4i32,
        ENTITIES = 5i32,
        NMTOKEN = 6i32,
        NMTOKENS = 7i32,
        NOTATION = 8i32,
        ENUMERATION = 9i32,
        QName = 10i32,
        NCName = 11i32,
        None = 12i32,
    }
}
