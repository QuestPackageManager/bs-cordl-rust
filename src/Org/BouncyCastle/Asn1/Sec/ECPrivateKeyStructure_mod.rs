use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Sec+ECPrivateKeyStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Sec", "ECPrivateKeyStructure", feature = "Org+BouncyCastle+Asn1+Sec+ECPrivateKeyStructure")]
    class ECPrivateKeyStructure: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Sec::ECPrivateKeyStructure>;
            virtual(6) fn GetKey() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn GetObjectInTag(tagNo: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(8) fn GetParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(7) fn GetPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger1(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_Asn1Encodable3(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_BigInteger_DerBitString_Asn1Encodable4(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_BigInteger2(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_BigInteger_Asn1Encodable5(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_BigInteger_DerBitString_Asn1Encodable6(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger1(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_Asn1Encodable3(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_BigInteger_DerBitString_Asn1Encodable4(key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_BigInteger2(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_BigInteger_Asn1Encodable5(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_BigInteger_DerBitString_Asn1Encodable6(orderBitLength: i32, key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
        }
    }
}
