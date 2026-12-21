use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiStatusEncodable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiStatusEncodable", feature = "Org+BouncyCastle+Asn1+Cmp+PkiStatusEncodable")]
    class PkiStatusEncodable: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusEncodable>;
            ctor fn New_DerInteger1(status: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            ctor fn New_PkiStatus0(status: crate::Org::BouncyCastle::Asn1::Cmp::PkiStatus);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_DerInteger1(status: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn _ctor_PkiStatus0(status: crate::Org::BouncyCastle::Asn1::Cmp::PkiStatus) = ".ctor";
            virtual(6) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
