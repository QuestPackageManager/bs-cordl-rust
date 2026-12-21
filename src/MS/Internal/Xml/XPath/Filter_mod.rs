use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Filter")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Filter", feature = "MS+Internal+Xml+XPath+Filter")]
    class Filter: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
            pub _condition: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
        }
        methods {
            ctor fn New(input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, condition: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            inst fn _ctor(input: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, condition: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
