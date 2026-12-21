use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSubstitutionGroup")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSubstitutionGroup", feature = "System+Xml+Schema+XmlSchemaSubstitutionGroup")]
    class XmlSchemaSubstitutionGroup: crate::System::Xml::Schema::XmlSchemaObject {
        fields {
            pub membersList: __il::Gc<crate::System::Collections::ArrayList>,
            pub examplar: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Examplar() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn set_Examplar(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
