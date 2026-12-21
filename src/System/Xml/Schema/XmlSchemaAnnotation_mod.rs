use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAnnotation")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAnnotation", feature = "System+Xml+Schema+XmlSchemaAnnotation")]
    class XmlSchemaAnnotation: crate::System::Xml::Schema::XmlSchemaObject {
        fields {
            pub id: __il::Gc<__il::Il2CppString>,
            pub items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>,
        }
        methods {
            ctor fn New();
            virtual(9) fn SetUnhandledAttributes(moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_IdAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Items() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn set_IdAttribute(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
