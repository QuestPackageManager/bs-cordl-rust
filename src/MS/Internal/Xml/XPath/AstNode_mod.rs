use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+AstNode")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "AstNode", feature = "MS+Internal+Xml+XPath+AstNode")]
    class AstNode: __il::Il2CppObject, contract = AstNode_Methods {
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+AstNode+AstType")]
            pub AstType = crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            abstract(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+AstNode+AstType")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "AstNode/AstType")]
    enum AstNode_AstType: i32 {
        Axis = 0i32,
        ConstantOperand = 3i32,
        Error = 8i32,
        Filter = 2i32,
        Function = 4i32,
        Group = 5i32,
        Operator = 1i32,
        Root = 6i32,
        Variable = 7i32,
    }
}
