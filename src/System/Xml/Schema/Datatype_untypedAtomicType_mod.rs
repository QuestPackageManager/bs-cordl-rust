use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_untypedAtomicType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_untypedAtomicType", feature = "System+Xml+Schema+Datatype_untypedAtomicType")]
    class Datatype_untypedAtomicType: crate::System::Xml::Schema::Datatype_anyAtomicType {
        methods {
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
