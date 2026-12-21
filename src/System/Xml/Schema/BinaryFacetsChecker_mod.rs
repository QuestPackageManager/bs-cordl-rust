use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+BinaryFacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "BinaryFacetsChecker", feature = "System+Xml+Schema+BinaryFacetsChecker")]
    class BinaryFacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            virtual(14) fn CheckValueFacets_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            virtual(5) fn CheckValueFacets_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception> = "CheckValueFacets";
            inst fn MatchEnumeration_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            virtual(17) fn MatchEnumeration_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool = "MatchEnumeration";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
