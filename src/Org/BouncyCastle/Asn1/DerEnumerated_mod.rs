use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerEnumerated")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerEnumerated", feature = "Org+BouncyCastle+Asn1+DerEnumerated")]
    class DerEnumerated: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub start: i32,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromOctetString(enc: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated> = "GetInstance";
            inst fn HasValue(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            ctor fn New_BigInteger2(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_0(val: i32);
            ctor fn New_i64_1(val: i64);
            inst fn _ctor_BigInteger2(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_0(val: i32) = ".ctor";
            inst fn _ctor_i64_1(val: i64) = ".ctor";
            inst fn get_IntValueExact() -> i32;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
