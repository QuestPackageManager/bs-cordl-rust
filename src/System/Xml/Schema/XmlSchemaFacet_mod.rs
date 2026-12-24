use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaFacet")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaFacet", feature = "System+Xml+Schema+XmlSchemaFacet")]
    class XmlSchemaFacet: crate::System::Xml::Schema::XmlSchemaAnnotated, contract = XmlSchemaFacet_Methods {
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub isFixed: bool,
            pub facetType: crate::System::Xml::Schema::FacetType,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_FacetType() -> crate::System::Xml::Schema::FacetType;
            virtual(14) fn get_IsFixed() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_FacetType(value: crate::System::Xml::Schema::FacetType);
            virtual(15) fn set_IsFixed(value: bool);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
