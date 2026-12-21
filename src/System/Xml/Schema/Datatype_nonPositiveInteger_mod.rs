use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_nonPositiveInteger")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_nonPositiveInteger", feature = "System+Xml+Schema+Datatype_nonPositiveInteger")]
    class Datatype_nonPositiveInteger: crate::System::Xml::Schema::Datatype_integer {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(11) fn get_HasValueFacets() -> bool;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
