use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathNavigator")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathNavigator", feature = "System+Xml+XPath+XPathNavigator")]
    class XPathNavigator: crate::System::Xml::XPath::XPathItem, contract = XPathNavigator_Methods {
        implements {
            crate::System::ICloneable,
            crate::System::Xml::IXmlNamespaceResolver,
        }
        methods {
            abstract(23) fn Clone() -> __il::Gc<crate::System::Xml::XPath::XPathNavigator>;
            virtual(22) fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            abstract(33) fn IsSamePosition(other: __il::Gc<crate::System::Xml::XPath::XPathNavigator>) -> bool;
            static fn IsText(_cordl_type: crate::System::Xml::XPath::XPathNodeType) -> bool;
            virtual(20) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(21) fn LookupPrefix(namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            abstract(30) fn MoveToFirstNamespace(namespaceScope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            virtual(29) fn MoveToNamespace(name: __il::Gc<__il::Il2CppString>) -> bool;
            abstract(31) fn MoveToNextNamespace(namespaceScope: crate::System::Xml::XPath::XPathNamespaceScope) -> bool;
            abstract(32) fn MoveToParent() -> bool;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn ValueAs(returnType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            abstract(25) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            abstract(19) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            abstract(26) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            abstract(24) fn get_NodeType() -> crate::System::Xml::XPath::XPathNodeType;
            abstract(27) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(34) fn get_SchemaInfo() -> __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>;
            virtual(6) fn get_TypedValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(28) fn get_UnderlyingObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn get_ValueAsBoolean() -> bool;
            virtual(9) fn get_ValueAsDateTime() -> crate::System::DateTime;
            virtual(10) fn get_ValueAsDouble() -> f64;
            virtual(11) fn get_ValueAsInt() -> i32;
            virtual(12) fn get_ValueAsLong() -> i64;
            virtual(7) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(4) fn get_XmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
        }
    }
}
