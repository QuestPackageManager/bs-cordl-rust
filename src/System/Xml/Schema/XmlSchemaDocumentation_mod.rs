use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaDocumentation")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaDocumentation", feature = "System+Xml+Schema+XmlSchemaDocumentation")]
    class XmlSchemaDocumentation: crate::System::Xml::Schema::XmlSchemaObject {
        fields {
            pub source: __il::Gc<__il::Il2CppString>,
            pub language: __il::Gc<__il::Il2CppString>,
            pub markup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_Language(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Markup(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlNode>>>);
            inst fn set_Source(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
