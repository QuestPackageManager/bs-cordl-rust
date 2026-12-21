use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Operand")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Operand", feature = "MS+Internal+Xml+XPath+Operand")]
    class Operand: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _type: crate::System::Xml::XPath::XPathResultType,
            pub _val: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New_Il2CppString0(val: __il::Gc<__il::Il2CppString>);
            ctor fn New_f64_1(val: f64);
            inst fn _ctor_Il2CppString0(val: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_f64_1(val: f64) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
