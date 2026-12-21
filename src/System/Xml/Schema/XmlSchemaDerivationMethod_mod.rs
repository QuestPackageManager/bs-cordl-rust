use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaDerivationMethod")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaDerivationMethod")]
    enum XmlSchemaDerivationMethod: i32 {
        All = 255i32,
        Empty = 0i32,
        Extension = 2i32,
        List = 8i32,
        None = 256i32,
        Restriction = 4i32,
        Substitution = 1i32,
        Union = 16i32,
    }
}
