use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathNamespaceScope")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathNamespaceScope")]
    enum XPathNamespaceScope: i32 {
        All = 0i32,
        ExcludeXml = 1i32,
        Local = 2i32,
    }
}
