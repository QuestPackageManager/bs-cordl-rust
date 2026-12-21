use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+Pkcs12PbeParams")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "Pkcs12PbeParams", feature = "Org+BouncyCastle+Asn1+Pkcs+Pkcs12PbeParams")]
    class Pkcs12PbeParams: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub iterations: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub iv: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::Pkcs12PbeParams>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_i32_0(salt: __il::Gc<__il::Il2CppArray<u8>>, iterations: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_0(salt: __il::Gc<__il::Il2CppArray<u8>>, iterations: i32) = ".ctor";
            inst fn get_Iterations() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
