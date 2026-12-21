use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_NMTOKEN")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_NMTOKEN", feature = "System+Xml+Schema+Datatype_NMTOKEN")]
    class Datatype_NMTOKEN: crate::System::Xml::Schema::Datatype_token {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
