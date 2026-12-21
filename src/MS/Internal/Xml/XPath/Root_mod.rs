use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Root")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Root", feature = "MS+Internal+Xml+XPath+Root")]
    class Root: crate::MS::Internal::Xml::XPath::AstNode {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
