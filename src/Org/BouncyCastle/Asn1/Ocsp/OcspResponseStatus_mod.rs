use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+OcspResponseStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "OcspResponseStatus", feature = "Org+BouncyCastle+Asn1+Ocsp+OcspResponseStatus")]
    class OcspResponseStatus: crate::Org::BouncyCastle::Asn1::DerEnumerated {
        consts {
            InternalError: i32 = 2i32;
            MalformedRequest: i32 = 1i32;
            SignatureRequired: i32 = 5i32;
            Successful: i32 = 0i32;
            TryLater: i32 = 3i32;
            Unauthorized: i32 = 6i32;
        }
        methods {
            ctor fn New_DerEnumerated1(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>);
            ctor fn New_i32_0(value: i32);
            inst fn _ctor_DerEnumerated1(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
        }
    }
}
