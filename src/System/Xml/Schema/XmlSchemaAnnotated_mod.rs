use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAnnotated")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAnnotated", feature = "System+Xml+Schema+XmlSchemaAnnotated")]
    class XmlSchemaAnnotated: crate::System::Xml::Schema::XmlSchemaObject {
        fields {
            pub id: __il::Gc<__il::Il2CppString>,
            pub annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>,
            pub moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            ctor fn New();
            virtual(9) fn SetUnhandledAttributes(moreAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_Annotation() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_IdAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UnhandledAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>;
            inst fn set_Annotation(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            virtual(8) fn set_IdAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_UnhandledAttributes(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlAttribute>>>);
        }
    }
}
