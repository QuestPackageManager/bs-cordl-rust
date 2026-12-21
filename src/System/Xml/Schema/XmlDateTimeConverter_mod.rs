use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlDateTimeConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlDateTimeConverter", feature = "System+Xml+Schema+XmlDateTimeConverter")]
    class XmlDateTimeConverter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            virtual(58) fn ChangeType_DateTime0(value: crate::System::DateTime, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver2(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver1(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            virtual(40) fn ToDateTimeOffset_DateTime0(value: crate::System::DateTime) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(42) fn ToDateTimeOffset_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(41) fn ToDateTimeOffset_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTimeOffset = "ToDateTimeOffset";
            virtual(37) fn ToDateTime_DateTimeOffset0(value: crate::System::DateTimeOffset) -> crate::System::DateTime = "ToDateTime";
            virtual(39) fn ToDateTime_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime = "ToDateTime";
            virtual(38) fn ToDateTime_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime = "ToDateTime";
            virtual(49) fn ToString_DateTime0(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(50) fn ToString_DateTimeOffset1(value: crate::System::DateTimeOffset) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver2(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
