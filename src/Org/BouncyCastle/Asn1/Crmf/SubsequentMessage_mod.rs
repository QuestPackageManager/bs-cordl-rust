use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+SubsequentMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "SubsequentMessage", feature = "Org+BouncyCastle+Asn1+Crmf+SubsequentMessage")]
    class SubsequentMessage: crate::Org::BouncyCastle::Asn1::DerInteger {
        methods {
            ctor fn New(value: i32);
            static fn ValueOf(value: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SubsequentMessage>;
            inst fn _ctor(value: i32) = ".ctor";
        }
    }
}
