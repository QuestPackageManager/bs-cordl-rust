use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+XPathParser")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "XPathParser", feature = "MS+Internal+Xml+XPath+XPathParser")]
    class XPathParser: __il::Il2CppObject {
        fields {
            pub _scanner: __il::Gc<crate::MS::Internal::Xml::XPath::XPathScanner>,
            pub _parseDepth: i32,
        }
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+XPathParser+ParamInfo")]
            pub ParamInfo = crate::MS::Internal::Xml::XPath::XPathParser_ParamInfo;
        }
        methods {
            inst fn CheckNodeSet(t: crate::System::Xml::XPath::XPathResultType);
            inst fn CheckToken(t: crate::MS::Internal::Xml::XPath::XPathScanner_LexKind);
            static fn CreateAxesTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::MS::Internal::Xml::XPath::Axis_AxisType>>;
            static fn CreateFunctionTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::MS::Internal::Xml::XPath::XPathParser_ParamInfo>>>;
            inst fn GetAxis() -> crate::MS::Internal::Xml::XPath::Axis_AxisType;
            static fn IsNodeType(scaner: __il::Gc<crate::MS::Internal::Xml::XPath::XPathScanner>) -> bool;
            static fn IsPrimaryExpr(scanner: __il::Gc<crate::MS::Internal::Xml::XPath::XPathScanner>) -> bool;
            static fn IsStep(lexKind: crate::MS::Internal::Xml::XPath::XPathScanner_LexKind) -> bool;
            ctor fn New(scanner: __il::Gc<crate::MS::Internal::Xml::XPath::XPathScanner>);
            inst fn NextLex();
            inst fn ParseAdditiveExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseAndExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseEqualityExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseExpression(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseFilterExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseLocationPath(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseMethod(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseMultiplicativeExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseNodeTest(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>, axisType: crate::MS::Internal::Xml::XPath::Axis_AxisType, nodeType: crate::System::Xml::XPath::XPathNodeType) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseOrExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParsePathExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParsePredicate(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParsePrimaryExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseRelationalExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseRelativeLocationPath(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseStep(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseUnaryExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn ParseUnionExpr(qyInput: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            static fn ParseXPathExpression(xpathExpression: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>;
            inst fn PassToken(t: crate::MS::Internal::Xml::XPath::XPathScanner_LexKind);
            inst fn TestOp(op: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(scanner: __il::Gc<crate::MS::Internal::Xml::XPath::XPathScanner>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+XPathParser+ParamInfo")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "XPathParser/ParamInfo", feature = "MS+Internal+Xml+XPath+XPathParser+ParamInfo")]
    class XPathParser_ParamInfo: __il::Il2CppObject {
        fields {
            pub _ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType,
            pub _minargs: i32,
            pub _maxargs: i32,
            pub _argTypes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XPath::XPathResultType>>,
        }
        methods {
            ctor fn New(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, minargs: i32, maxargs: i32, argTypes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XPath::XPathResultType>>);
            inst fn _ctor(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, minargs: i32, maxargs: i32, argTypes: __il::Gc<__il::Il2CppArray<crate::System::Xml::XPath::XPathResultType>>) = ".ctor";
            inst fn get_ArgTypes() -> __il::Gc<__il::Il2CppArray<crate::System::Xml::XPath::XPathResultType>>;
            inst fn get_FType() -> crate::MS::Internal::Xml::XPath::Function_FunctionType;
            inst fn get_Maxargs() -> i32;
            inst fn get_Minargs() -> i32;
        }
    }
}
