use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathItem")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathItem", feature = "System+Xml+XPath+XPathItem")]
    class XPathItem: __il::Il2CppObject, contract = XPathItem_Methods {
        methods {
            ctor fn New();
            abstract(14) fn ValueAs_IXmlNamespaceResolver1(returnType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ValueAs";
            virtual(13) fn ValueAs_Type0(returnType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ValueAs";
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_TypedValue() -> __il::Gc<__il::Il2CppObject>;
            abstract(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            abstract(8) fn get_ValueAsBoolean() -> bool;
            abstract(9) fn get_ValueAsDateTime() -> crate::System::DateTime;
            abstract(10) fn get_ValueAsDouble() -> f64;
            abstract(11) fn get_ValueAsInt() -> i32;
            abstract(12) fn get_ValueAsLong() -> i64;
            abstract(7) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            abstract(4) fn get_XmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
        }
    }
}
