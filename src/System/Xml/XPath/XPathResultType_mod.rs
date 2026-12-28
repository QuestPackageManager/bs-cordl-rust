use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathResultType")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathResultType")]
    enum XPathResultType: i32 {
        Number = 0i32,
        Navigator = 1i32,
        Boolean = 2i32,
        NodeSet = 3i32,
        Any = 5i32,
        Error = 6i32,
        ;
        String = Navigator,
    }
}
