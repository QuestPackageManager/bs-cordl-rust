use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathNodeType")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathNodeType")]
    enum XPathNodeType: i32 {
        All = 9i32,
        Attribute = 2i32,
        Comment = 8i32,
        Element = 1i32,
        Namespace = 3i32,
        ProcessingInstruction = 7i32,
        Root = 0i32,
        SignificantWhitespace = 5i32,
        Text = 4i32,
        Whitespace = 6i32,
    }
}
