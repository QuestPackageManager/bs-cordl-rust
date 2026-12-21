use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlAnyConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlAnyConverter", feature = "System+Xml+Schema+XmlAnyConverter")]
    class XmlAnyConverter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            inst fn ChangeTypeWildcardDestination(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTypeWildcardSource(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(58) fn ChangeType_DateTime1(value: crate::System::DateTime, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(56) fn ChangeType_Decimal2(value: crate::System::Decimal, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver7(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver6(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(53) fn ChangeType__cordl_bool0(value: bool, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(57) fn ChangeType_f64_3(value: f64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(54) fn ChangeType_i32_4(value: i32, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(55) fn ChangeType_i64_5(value: i64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            ctor fn New(typeCode: crate::System::Xml::Schema::XmlTypeCode);
            virtual(9) fn ToBoolean(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(39) fn ToDateTime(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime;
            virtual(42) fn ToDateTimeOffset(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTimeOffset;
            virtual(23) fn ToDecimal(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal;
            virtual(29) fn ToDouble(value: __il::Gc<__il::Il2CppObject>) -> f64;
            virtual(15) fn ToInt32(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(21) fn ToInt64(value: __il::Gc<__il::Il2CppObject>) -> i64;
            inst fn ToNavigator(nav: __il::Gc<crate::System::Xml::XPath::XPathNavigator>) -> __il::Gc<crate::System::Xml::XPath::XPathNavigator>;
            virtual(32) fn ToSingle(value: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn _ctor(typeCode: crate::System::Xml::Schema::XmlTypeCode) = ".ctor";
        }
    }
}
