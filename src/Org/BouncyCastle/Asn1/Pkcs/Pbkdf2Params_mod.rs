use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+Pbkdf2Params")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "Pbkdf2Params", feature = "Org+BouncyCastle+Asn1+Pkcs+Pbkdf2Params")]
    class Pbkdf2Params: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub octStr: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub iterationCount: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub keyLength: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub prf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::Pbkdf2Params>;
            inst fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_i32_1(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            ctor fn New_Il2CppArray_i32_AlgorithmIdentifier4(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, prf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Il2CppArray_i32_i32_2(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, keyLength: i32);
            ctor fn New_Il2CppArray_i32_i32_AlgorithmIdentifier3(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, keyLength: i32, prf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_AlgorithmIdentifier4(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, prf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_2(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, keyLength: i32) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_AlgorithmIdentifier3(salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, keyLength: i32, prf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn get_IsDefaultPrf() -> bool;
            inst fn get_IterationCount() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_KeyLength() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Prf() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
