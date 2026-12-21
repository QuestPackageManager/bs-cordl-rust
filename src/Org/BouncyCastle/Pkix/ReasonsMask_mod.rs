use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+ReasonsMask")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "ReasonsMask", feature = "Org+BouncyCastle+Pkix+ReasonsMask")]
    class ReasonsMask: __il::Il2CppObject {
        fields {
            pub _reasons: i32,
        }
        methods {
            inst fn AddReasons(mask: __il::Gc<crate::Org::BouncyCastle::Pkix::ReasonsMask>);
            inst fn HasNewReasons(mask: __il::Gc<crate::Org::BouncyCastle::Pkix::ReasonsMask>) -> bool;
            inst fn Intersect(mask: __il::Gc<crate::Org::BouncyCastle::Pkix::ReasonsMask>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::ReasonsMask>;
            ctor fn New_1();
            ctor fn New_i32_0(reasons: i32);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_i32_0(reasons: i32) = ".ctor";
            inst fn get_IsAllReasons() -> bool;
            inst fn get_Reasons() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>;
        }
    }
}
