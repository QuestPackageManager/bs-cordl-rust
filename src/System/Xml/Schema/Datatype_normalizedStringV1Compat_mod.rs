use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_normalizedStringV1Compat")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_normalizedStringV1Compat", feature = "System+Xml+Schema+Datatype_normalizedStringV1Compat")]
    class Datatype_normalizedStringV1Compat: crate::System::Xml::Schema::Datatype_string {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_HasValueFacets() -> bool;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
