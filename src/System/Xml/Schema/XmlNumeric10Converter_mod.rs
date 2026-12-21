use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlNumeric10Converter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlNumeric10Converter", feature = "System+Xml+Schema+XmlNumeric10Converter")]
    class XmlNumeric10Converter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            inst fn ChangeTypeWildcardDestination(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTypeWildcardSource(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(56) fn ChangeType_Decimal0(value: crate::System::Decimal, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver4(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver3(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(54) fn ChangeType_i32_1(value: i32, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(55) fn ChangeType_i64_2(value: i64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            virtual(23) fn ToDecimal_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal = "ToDecimal";
            virtual(22) fn ToDecimal_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> crate::System::Decimal = "ToDecimal";
            virtual(15) fn ToInt32_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> i32 = "ToInt32";
            virtual(14) fn ToInt32_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> i32 = "ToInt32";
            virtual(11) fn ToInt32_i64_0(value: i64) -> i32 = "ToInt32";
            virtual(21) fn ToInt64_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> i64 = "ToInt64";
            virtual(20) fn ToInt64_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> i64 = "ToInt64";
            virtual(17) fn ToInt64_i32_0(value: i32) -> i64 = "ToInt64";
            virtual(46) fn ToString_Decimal0(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver3(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(44) fn ToString_i32_1(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(45) fn ToString_i64_2(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
