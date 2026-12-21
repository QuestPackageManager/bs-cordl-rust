use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_language")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_language", feature = "System+Xml+Schema+Datatype_language")]
    class Datatype_language: crate::System::Xml::Schema::Datatype_token {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
