use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_normalizedString")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_normalizedString", feature = "System+Xml+Schema+Datatype_normalizedString")]
    class Datatype_normalizedString: crate::System::Xml::Schema::Datatype_string {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(11) fn get_HasValueFacets() -> bool;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
