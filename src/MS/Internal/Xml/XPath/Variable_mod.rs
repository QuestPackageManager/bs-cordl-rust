use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Variable")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Variable", feature = "MS+Internal+Xml+XPath+Variable")]
    class Variable: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _localname: __il::Gc<__il::Il2CppString>,
            pub _prefix: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
