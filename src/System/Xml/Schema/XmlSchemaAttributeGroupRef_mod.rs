use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAttributeGroupRef")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAttributeGroupRef", feature = "System+Xml+Schema+XmlSchemaAttributeGroupRef")]
    class XmlSchemaAttributeGroupRef: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub refName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_RefName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_RefName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
