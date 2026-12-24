use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAttributeTableGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAttributeTableGenerator", feature = "Org+BouncyCastle+Cms+CmsAttributeTableGenerator")]
    interface CmsAttributeTableGenerator, contract = CmsAttributeTableGenerator_Methods {
        methods {
            virtual(0) fn GetAttributes(parameters: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
        }
    }
}
