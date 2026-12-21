use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_token")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_token", feature = "System+Xml+Schema+Datatype_token")]
    class Datatype_token: crate::System::Xml::Schema::Datatype_normalizedString {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
