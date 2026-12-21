use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaImport")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaImport", feature = "System+Xml+Schema+XmlSchemaImport")]
    class XmlSchemaImport: crate::System::Xml::Schema::XmlSchemaExternal {
        fields {
            pub ns: __il::Gc<__il::Il2CppString>,
            pub annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
