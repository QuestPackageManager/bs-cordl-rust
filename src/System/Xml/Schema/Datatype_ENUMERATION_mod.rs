use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_ENUMERATION")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_ENUMERATION", feature = "System+Xml+Schema+Datatype_ENUMERATION")]
    class Datatype_ENUMERATION: crate::System::Xml::Schema::Datatype_NMTOKEN {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
        }
    }
}
