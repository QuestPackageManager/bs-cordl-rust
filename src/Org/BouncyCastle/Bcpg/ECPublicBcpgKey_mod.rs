use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ECPublicBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ECPublicBcpgKey", feature = "Org+BouncyCastle+Bcpg+ECPublicBcpgKey")]
    class ECPublicBcpgKey: crate::Org::BouncyCastle::Bcpg::BcpgObject, contract = ECPublicBcpgKey_Methods {
        implements {
            crate::Org::BouncyCastle::Bcpg::IBcpgKey,
        }
        fields {
            pub oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub point: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(4) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_DerObjectIdentifier_BigInteger2(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encodedPoint: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_DerObjectIdentifier_ECPoint1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            static fn ReadBytesOfEncodedLength(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_BigInteger2(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, encodedPoint: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_ECPoint1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) = ".ctor";
            virtual(8) fn get_CurveOid() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_EncodedPoint() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
