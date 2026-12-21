use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerInteger")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerInteger", feature = "Org+BouncyCastle+Asn1+DerInteger")]
    class DerInteger: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub start: i32,
        }
        consts {
            AllowUnsafeProperty: &'static str = "Org.BouncyCastle.Asn1.AllowUnsafeInteger";
            SignExtSigned: i32 = -1i32;
            SignExtUnsigned: i32 = 255i32;
        }
        methods {
            static fn AllowUnsafe() -> bool;
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger> = "GetInstance";
            inst fn HasValue(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            static fn IntValue(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, signExt: i32) -> i32;
            static fn IsMalformed(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn LongValue(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, signExt: i32) -> i64;
            ctor fn New_BigInteger2(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray__cordl_bool4(bytes: __il::Gc<__il::Il2CppArray<u8>>, clone: bool);
            ctor fn New_i32_0(value: i32);
            ctor fn New_i64_1(value: i64);
            static fn SignBytesToSkip(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BigInteger2(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool4(bytes: __il::Gc<__il::Il2CppArray<u8>>, clone: bool) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn _ctor_i64_1(value: i64) = ".ctor";
            inst fn get_IntPositiveValueExact() -> i32;
            inst fn get_IntValueExact() -> i32;
            inst fn get_LongValueExact() -> i64;
            inst fn get_PositiveValue() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
