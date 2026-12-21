use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathItem")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathItem", feature = "System+Xml+XPath+XPathItem")]
    class XPathItem: __il::Il2CppObject {
        methods {
            ctor fn New();
            virtual(14) fn ValueAs_IXmlNamespaceResolver1(returnType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ValueAs";
            virtual(13) fn ValueAs_Type0(returnType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ValueAs";
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_TypedValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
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
