use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+IControl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "IControl", feature = "Org+BouncyCastle+Crmf+IControl")]
    interface IControl, contract = IControl_Methods {
        methods {
            virtual(0) fn get_Type() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(1) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
