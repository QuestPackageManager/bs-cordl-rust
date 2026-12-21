use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_anyAtomicType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_anyAtomicType", feature = "System+Xml+Schema+Datatype_anyAtomicType")]
    class Datatype_anyAtomicType: crate::System::Xml::Schema::Datatype_anySimpleType {
        methods {
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
