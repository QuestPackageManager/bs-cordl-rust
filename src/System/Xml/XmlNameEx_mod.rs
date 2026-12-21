use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNameEx")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNameEx", feature = "System+Xml+XmlNameEx")]
    class XmlNameEx: crate::System::Xml::XmlName {
        fields {
            pub flags: u8,
            pub memberType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub decl: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(18) fn Equals(schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> bool;
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, hashCode: i32, ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>, next: __il::Gc<crate::System::Xml::XmlName>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>);
            inst fn SetIsDefault(value: bool);
            inst fn SetIsNil(value: bool);
            inst fn SetValidity(value: crate::System::Xml::Schema::XmlSchemaValidity);
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, hashCode: i32, ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>, next: __il::Gc<crate::System::Xml::XmlName>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) = ".ctor";
            virtual(12) fn get_IsDefault() -> bool;
            virtual(13) fn get_IsNil() -> bool;
            virtual(14) fn get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            virtual(17) fn get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            virtual(16) fn get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            virtual(15) fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            virtual(11) fn get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity;
        }
    }
}
