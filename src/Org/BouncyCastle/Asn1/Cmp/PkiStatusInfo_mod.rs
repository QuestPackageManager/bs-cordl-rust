use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiStatusInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiStatusInfo", feature = "Org+BouncyCastle+Asn1+Cmp+PkiStatusInfo")]
    class PkiStatusInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub statusString: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>,
            pub failInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_i32_1(status: i32);
            ctor fn New_i32_PkiFreeText2(status: i32, statusString: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>);
            ctor fn New_i32_PkiFreeText_PkiFailureInfo3(status: i32, statusString: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>, failInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFailureInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_i32_1(status: i32) = ".ctor";
            inst fn _ctor_i32_PkiFreeText2(status: i32, statusString: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>) = ".ctor";
            inst fn _ctor_i32_PkiFreeText_PkiFailureInfo3(status: i32, statusString: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>, failInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFailureInfo>) = ".ctor";
            inst fn get_FailInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_StatusString() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>;
        }
    }
}
