use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Function")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Function", feature = "MS+Internal+Xml+XPath+Function")]
    class Function: crate::MS::Internal::Xml::XPath::AstNode {
        fields {
            pub _functionType: crate::MS::Internal::Xml::XPath::Function_FunctionType,
            pub _argumentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::MS::Internal::Xml::XPath::AstNode>>>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _prefix: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+Function+FunctionType")]
            pub FunctionType = crate::MS::Internal::Xml::XPath::Function_FunctionType;
        }
        methods {
            ctor fn New_Function_FunctionType_AstNode2(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, arg: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>);
            ctor fn New_Function_FunctionType_List_1_0(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, argumentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::MS::Internal::Xml::XPath::AstNode>>>);
            ctor fn New_Il2CppString_Il2CppString_List_1_1(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, argumentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::MS::Internal::Xml::XPath::AstNode>>>);
            inst fn _ctor_Function_FunctionType_AstNode2(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, arg: __il::Gc<crate::MS::Internal::Xml::XPath::AstNode>) = ".ctor";
            inst fn _ctor_Function_FunctionType_List_1_0(ftype: crate::MS::Internal::Xml::XPath::Function_FunctionType, argumentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::MS::Internal::Xml::XPath::AstNode>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_List_1_1(prefix: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, argumentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::MS::Internal::Xml::XPath::AstNode>>>) = ".ctor";
            virtual(5) fn get_ReturnType() -> crate::System::Xml::XPath::XPathResultType;
            virtual(4) fn get_Type() -> crate::MS::Internal::Xml::XPath::AstNode_AstType;
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+Function+FunctionType")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "Function/FunctionType")]
    enum Function_FunctionType: i32 {
        FuncBoolean = 8i32,
        FuncCeiling = 25i32,
        FuncConcat = 13i32,
        FuncContains = 15i32,
        FuncCount = 2i32,
        FuncFalse = 11i32,
        FuncFloor = 24i32,
        FuncID = 3i32,
        FuncLang = 22i32,
        FuncLast = 0i32,
        FuncLocalName = 4i32,
        FuncName = 6i32,
        FuncNameSpaceUri = 5i32,
        FuncNormalize = 20i32,
        FuncNot = 12i32,
        FuncNumber = 9i32,
        FuncPosition = 1i32,
        FuncRound = 26i32,
        FuncStartsWith = 14i32,
        FuncString = 7i32,
        FuncStringLength = 19i32,
        FuncSubstring = 18i32,
        FuncSubstringAfter = 17i32,
        FuncSubstringBefore = 16i32,
        FuncSum = 23i32,
        FuncTranslate = 21i32,
        FuncTrue = 10i32,
        FuncUserDefined = 27i32,
    }
}
