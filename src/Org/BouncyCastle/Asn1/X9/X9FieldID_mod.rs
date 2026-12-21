use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9FieldID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9FieldID", feature = "Org+BouncyCastle+Asn1+X9+X9FieldID")]
    class X9FieldID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9FieldID>;
            ctor fn New_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger0(primeP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_i32_1(m: i32, k1: i32);
            ctor fn New_i32_i32_i32_i32_2(m: i32, k1: i32, k2: i32, k3: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger0(primeP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_i32_1(m: i32, k1: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_2(m: i32, k1: i32, k2: i32, k3: i32) = ".ctor";
            inst fn get_Identifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
