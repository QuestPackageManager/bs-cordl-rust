use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Group")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Group", feature = "MS+Internal+Xml+XPath+Group")]
    class Group: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _groupNode: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
        }
        methods {
            ctor fn New(groupNode: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            inst fn _ctor(groupNode: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
