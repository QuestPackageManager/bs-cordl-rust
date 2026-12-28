use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Operator")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Operator", feature = "MS+Internal+Xml+XPath+Operator")]
    class Operator: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _opType: crate::MS::Internal::Xml::XPath::Operator_Op,
            pub _opnd1: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
            pub _opnd2: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>,
        }
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+Operator+Op")]
            pub Op = crate::MS::Internal::Xml::XPath::Operator_Op;
        }
        methods {
            ctor fn New(op: crate::MS::Internal::Xml::XPath::Operator_Op, opnd1: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, opnd2: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            inst fn _ctor(op: crate::MS::Internal::Xml::XPath::Operator_Op, opnd1: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, opnd2: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Operator+Op")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Operator/Op")]
    enum Operator_Op: i32 {
        INVALID = 0i32,
        OR = 1i32,
        AND = 2i32,
        EQ = 3i32,
        NE = 4i32,
        LT = 5i32,
        LE = 6i32,
        GT = 7i32,
        GE = 8i32,
        PLUS = 9i32,
        MINUS = 10i32,
        MUL = 11i32,
        DIV = 12i32,
        _cordl_MOD = 13i32 => "MOD",
        UNION = 14i32,
    }
}
