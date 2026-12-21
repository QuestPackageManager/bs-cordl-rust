use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSubstitutionGroupV1Compat")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSubstitutionGroupV1Compat", feature = "System+Xml+Schema+XmlSchemaSubstitutionGroupV1Compat")]
    class XmlSchemaSubstitutionGroupV1Compat: crate::System::Xml::Schema::XmlSchemaSubstitutionGroup {
        fields {
            pub choice: __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Choice() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaChoice>;
        }
    }
}
