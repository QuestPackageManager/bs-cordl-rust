use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+UnionFacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "UnionFacetsChecker", feature = "System+Xml+Schema+UnionFacetsChecker")]
    class UnionFacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            virtual(5) fn CheckValueFacets(value: __il::Gc<__il::Il2CppObject>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> __il::Gc<crate::System::Exception>;
            virtual(17) fn MatchEnumeration(value: __il::Gc<__il::Il2CppObject>, enumeration: __il::Gc<crate::System::Collections::ArrayList>, datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
