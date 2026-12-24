use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+XPathScanner")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "XPathScanner", feature = "MS+Internal+Xml+XPath+XPathScanner")]
    class XPathScanner: __il::Il2CppObject {
        fields {
            pub _xpathExpr: __il::Gc<__il::Il2CppString>,
            pub _xpathExprIndex: i32,
            pub _kind: crate::MS::Internal::Xml::XPath::XPathScanner_LexKind,
            pub _currentChar: __il::Il2CppChar,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _prefix: __il::Gc<__il::Il2CppString>,
            pub _stringValue: __il::Gc<__il::Il2CppString>,
            pub _numberValue: f64,
            pub _canBeFunction: bool,
            pub _xmlCharType: crate::System::Xml::XmlCharType,
        }
        types {
            #[cfg(feature = "MS+Internal+Xml+XPath+XPathScanner+LexKind")]
            pub LexKind = crate::MS::Internal::Xml::XPath::XPathScanner_LexKind;
        }
        methods {
            ctor fn New(xpathExpr: __il::Gc<__il::Il2CppString>);
            inst fn NextChar() -> bool;
            inst fn NextLex() -> bool;
            inst fn ScanFraction() -> f64;
            inst fn ScanName() -> __il::Gc<__il::Il2CppString>;
            inst fn ScanNumber() -> f64;
            inst fn ScanString() -> __il::Gc<__il::Il2CppString>;
            inst fn SkipSpace();
            inst fn _ctor(xpathExpr: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CanBeFunction() -> bool;
            inst fn get_CurrentChar() -> __il::Il2CppChar;
            inst fn get_Kind() -> crate::MS::Internal::Xml::XPath::XPathScanner_LexKind;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NumberValue() -> f64;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SourceText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_StringValue() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_MS+Internal+Xml+XPath+XPathScanner+LexKind")]
cordl_type! {
    #[il2cpp("MS.Internal.Xml.XPath", "XPathScanner/LexKind")]
    enum XPathScanner_LexKind: i32 {
        And = 65i32,
        Apos = 39i32,
        At = 64i32,
        Axe = 97i32,
        Bang = 33i32,
        Comma = 44i32,
        Dollar = 36i32,
        Dot = 46i32,
        DotDot = 68i32,
        Eof = 69i32,
        Eq = 61i32,
        Ge = 71i32,
        Gt = 62i32,
        LBracket = 91i32,
        LParens = 40i32,
        Le = 76i32,
        Lt = 60i32,
        Minus = 45i32,
        Name = 110i32,
        Ne = 78i32,
        Number = 100i32,
        Or = 79i32,
        Plus = 43i32,
        Quote = 34i32,
        RBracket = 93i32,
        RParens = 41i32,
        Slash = 47i32,
        SlashSlash = 83i32,
        Star = 42i32,
        String = 115i32,
        Union = 124i32,
    }
}
