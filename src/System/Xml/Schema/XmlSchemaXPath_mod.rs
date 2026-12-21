use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaXPath")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaXPath", feature = "System+Xml+Schema+XmlSchemaXPath")]
    class XmlSchemaXPath: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub xpath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XPath() -> __il::Gc<__il::Il2CppString>;
            inst fn set_XPath(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
