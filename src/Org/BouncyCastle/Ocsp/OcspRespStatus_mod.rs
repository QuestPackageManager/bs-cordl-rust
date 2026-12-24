use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspRespStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspRespStatus", feature = "Org+BouncyCastle+Ocsp+OcspRespStatus")]
    class OcspRespStatus: __il::Il2CppObject, contract = OcspRespStatus_Methods {
        consts {
            InternalError: i32 = 2i32;
            MalformedRequest: i32 = 1i32;
            SigRequired: i32 = 5i32;
            Successful: i32 = 0i32;
            TryLater: i32 = 3i32;
            Unauthorized: i32 = 6i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
