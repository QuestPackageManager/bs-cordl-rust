use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+DurationFacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "DurationFacetsChecker", feature = "System+Xml+Schema+DurationFacetsChecker")]
    class DurationFacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(15) fn CheckValueFacets_TimeSpan1(value: crate::System::TimeSpan, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(17) fn MatchEnumeration_Il2CppObject_XmlSchemaDatatype0(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            inst fn MatchEnumeration_TimeSpan1(value: crate::System::TimeSpan, enumeration: __il::Gc<crate::System::Collections::ArrayList>) -> bool = "MatchEnumeration";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
