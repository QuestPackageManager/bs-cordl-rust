use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaExternal")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaExternal", feature = "System+Xml+Schema+XmlSchemaExternal")]
    class XmlSchemaExternal: crate::System::Xml::Schema::XmlSchemaObject, contract = XmlSchemaExternal_Methods {
        fields {
            pub location: __il::Gc<__il::Il2CppString>,
            pub baseUri: __il::Gc<crate::System::Uri>,
            pub schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
            pub id: __il::Gc<__il::Il2CppString>,
            pub moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>,
            pub compositor: crate::System::Xml::Schema::Compositor,
        }
        methods {
            ctor fn New();
            virtual(9) fn SetUnhandledAttributes(moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_BaseUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_Compositor() -> crate::System::Xml::Schema::Compositor;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_IdAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Schema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema>;
            inst fn get_SchemaLocation() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BaseUri(value: __il::Gc<crate::System::Uri>);
            inst fn set_Compositor(value: crate::System::Xml::Schema::Compositor);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn set_IdAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Schema(value: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn set_SchemaLocation(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
