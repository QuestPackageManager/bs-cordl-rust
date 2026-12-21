use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaGroupRef")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaGroupRef", feature = "System+Xml+Schema+XmlSchemaGroupRef")]
    class XmlSchemaGroupRef: crate::System::Xml::Schema::XmlSchemaParticle {
        fields {
            pub refName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub particle: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>,
            pub refined: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>,
        }
        methods {
            ctor fn New();
            inst fn SetParticle(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>);
            inst fn _ctor() = ".ctor";
            inst fn get_Particle() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaGroupBase>;
            inst fn get_Redefined() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>;
            inst fn get_RefName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_Redefined(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaGroup>);
            inst fn set_RefName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
