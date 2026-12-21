use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+DefaultAuthenticatedAttributeTableGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "DefaultAuthenticatedAttributeTableGenerator", feature = "Org+BouncyCastle+Cms+DefaultAuthenticatedAttributeTableGenerator")]
    class DefaultAuthenticatedAttributeTableGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator,
        }
        fields {
            pub table: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            virtual(5) fn CreateStandardAttributeTable(parameters: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(6) fn GetAttributes(parameters: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New_0();
            ctor fn New_AttributeTable1(attributeTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AttributeTable1(attributeTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = ".ctor";
        }
    }
}
