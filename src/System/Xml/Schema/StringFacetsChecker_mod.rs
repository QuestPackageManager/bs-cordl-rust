use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+StringFacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "StringFacetsChecker", feature = "System+Xml+Schema+StringFacetsChecker")]
    class StringFacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            inst fn CheckBuiltInFacets(s: __il::Gc<__il::Il2CppString>, typeCode: crate::System::Xml::Schema::XmlTypeCode, verifyUri: bool) -> __il::Gc<crate::System::Exception>;
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(13) fn CheckValueFacets_Il2CppString1(value: __il::Gc<__il::Il2CppString>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            inst fn CheckValueFacets_Il2CppString__cordl_bool2(value: __il::Gc<__il::Il2CppString>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>, verifyUri: bool) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(17) fn MatchEnumeration_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            inst fn MatchEnumeration_Il2CppString1(value: __il::Gc<__il::Il2CppString>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_LanguagePattern() -> __il::Gc<crate::System::Text::RegularExpressions::Regex>;
        }
    }
}
