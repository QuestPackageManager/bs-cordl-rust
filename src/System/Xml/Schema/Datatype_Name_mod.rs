use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_Name")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_Name", feature = "System+Xml+Schema+Datatype_Name")]
    class Datatype_Name: crate::System::Xml::Schema::Datatype_token {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
