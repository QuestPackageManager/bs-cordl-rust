use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SimpleAttributeTableGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SimpleAttributeTableGenerator", feature = "Org+BouncyCastle+Cms+SimpleAttributeTableGenerator")]
    class SimpleAttributeTableGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator,
        }
        fields {
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
        }
        methods {
            virtual(5) fn GetAttributes(parameters: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New(attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
            inst fn _ctor(attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = ".ctor";
        }
    }
}
