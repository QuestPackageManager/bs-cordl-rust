use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_positiveInteger")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_positiveInteger", feature = "System+Xml+Schema+Datatype_positiveInteger")]
    class Datatype_positiveInteger: crate::System::Xml::Schema::Datatype_nonNegativeInteger {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
