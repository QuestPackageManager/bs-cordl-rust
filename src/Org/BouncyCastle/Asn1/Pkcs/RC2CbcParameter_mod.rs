use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+RC2CbcParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "RC2CbcParameter", feature = "Org+BouncyCastle+Asn1+Pkcs+RC2CbcParameter")]
    class RC2CbcParameter: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub iv: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RC2CbcParameter>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray0(iv: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_Il2CppArray1(parameterVersion: i32, iv: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray0(iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_Il2CppArray1(parameterVersion: i32, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_RC2ParameterVersion() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
