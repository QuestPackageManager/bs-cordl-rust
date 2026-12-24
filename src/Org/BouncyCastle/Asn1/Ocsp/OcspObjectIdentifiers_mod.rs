use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+OcspObjectIdentifiers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "OcspObjectIdentifiers", feature = "Org+BouncyCastle+Asn1+Ocsp+OcspObjectIdentifiers")]
    class OcspObjectIdentifiers: __il::Il2CppObject, contract = OcspObjectIdentifiers_Methods {
        consts {
            PkixOcspId: &'static str = "1.3.6.1.5.5.7.48.1";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
