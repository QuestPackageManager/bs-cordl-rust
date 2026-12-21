use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OCSPRespGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OCSPRespGenerator", feature = "Org+BouncyCastle+Ocsp+OCSPRespGenerator")]
    class OCSPRespGenerator: __il::Il2CppObject {
        consts {
            InternalError: i32 = 2i32;
            MalformedRequest: i32 = 1i32;
            SigRequired: i32 = 5i32;
            Successful: i32 = 0i32;
            TryLater: i32 = 3i32;
            Unauthorized: i32 = 6i32;
        }
        methods {
            inst fn Generate(status: i32, response: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Ocsp::OcspResp>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
