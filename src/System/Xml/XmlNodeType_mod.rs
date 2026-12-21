use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeType")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeType")]
    enum XmlNodeType: i32 {
        Attribute = 2i32,
        CDATA = 4i32,
        Comment = 8i32,
        Document = 9i32,
        DocumentFragment = 11i32,
        DocumentType = 10i32,
        Element = 1i32,
        EndElement = 15i32,
        EndEntity = 16i32,
        Entity = 6i32,
        EntityReference = 5i32,
        None = 0i32,
        Notation = 12i32,
        ProcessingInstruction = 7i32,
        SignificantWhitespace = 14i32,
        Text = 3i32,
        Whitespace = 13i32,
        XmlDeclaration = 17i32,
    }
}
