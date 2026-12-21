use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlNumeric2Converter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlNumeric2Converter", feature = "System+Xml+Schema+XmlNumeric2Converter")]
    class XmlNumeric2Converter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver2(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver1(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(57) fn ChangeType_f64_0(value: f64, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            virtual(29) fn ToDouble_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> f64 = "ToDouble";
            virtual(28) fn ToDouble_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> f64 = "ToDouble";
            virtual(32) fn ToSingle_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> f32 = "ToSingle";
            virtual(31) fn ToSingle_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> f32 = "ToSingle";
            virtual(30) fn ToSingle_f64_0(value: f64) -> f32 = "ToSingle";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver2(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(47) fn ToString_f32_1(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(48) fn ToString_f64_0(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
