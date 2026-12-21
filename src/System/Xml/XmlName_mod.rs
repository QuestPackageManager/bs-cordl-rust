use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlName")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlName", feature = "System+Xml+XmlName")]
    class XmlName: __il::Il2CppObject {
        implements {
            crate::System::Xml::Schema::IXmlSchemaInfo,
        }
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub hashCode: i32,
            pub ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>,
            pub next: __il::Gc<crate::System::Xml::XmlName>,
        }
        methods {
            static fn Create(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, hashCode: i32, ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>, next: __il::Gc<crate::System::Xml::XmlName>, schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> __il::Gc<crate::System::Xml::XmlName>;
            virtual(18) fn Equals(schemaInfo: __il::Gc<crate::System::Xml::Schema::IXmlSchemaInfo>) -> bool;
            static fn GetHashCode(name: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, hashCode: i32, ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>, next: __il::Gc<crate::System::Xml::XmlName>);
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, hashCode: i32, ownerDoc: __il::Gc<crate::System::Xml::XmlDocument>, next: __il::Gc<crate::System::Xml::XmlName>) = ".ctor";
            inst fn get_HashCode() -> i32;
            virtual(12) fn get_IsDefault() -> bool;
            virtual(13) fn get_IsNil() -> bool;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            virtual(16) fn get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            virtual(15) fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            virtual(11) fn get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity;
        }
    }
}
