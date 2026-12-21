use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+MacData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "MacData", feature = "Org+BouncyCastle+Asn1+Pkcs+MacData")]
    class MacData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub digInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>,
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub iterationCount: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::MacData>;
            inst fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DigestInfo_Il2CppArray_i32_1(digInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DigestInfo_Il2CppArray_i32_1(digInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
            inst fn get_IterationCount() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Mac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>;
        }
    }
}
