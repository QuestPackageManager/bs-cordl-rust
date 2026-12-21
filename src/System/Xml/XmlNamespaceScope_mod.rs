use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNamespaceScope")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamespaceScope")]
    enum XmlNamespaceScope: i32 {
        All = 0i32,
        ExcludeXml = 1i32,
        Local = 2i32,
    }
}
