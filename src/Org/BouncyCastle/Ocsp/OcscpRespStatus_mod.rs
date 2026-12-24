use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcscpRespStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcscpRespStatus", feature = "Org+BouncyCastle+Ocsp+OcscpRespStatus")]
    class OcscpRespStatus: crate::Org::BouncyCastle::Ocsp::OcspRespStatus, contract = OcscpRespStatus_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
