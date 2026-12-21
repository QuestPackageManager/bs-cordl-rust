use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Numeric2FacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Numeric2FacetsChecker", feature = "System+Xml+Schema+Numeric2FacetsChecker")]
    class Numeric2FacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(12) fn CheckValueFacets_f32_2(value: f32, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(11) fn CheckValueFacets_f64_1(value: f64, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(17) fn MatchEnumeration_Il2CppObject_XmlSchemaDatatype0(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            inst fn MatchEnumeration_f64_XmlValueConverter1(value: f64, enumeration: __il::Gc<crate::System::Collections::ArrayList>, valueConverter: __il::Gc<crate::System::Xml::Schema::XmlValueConverter>) -> bool = "MatchEnumeration";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
