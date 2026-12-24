use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+Pkcs5Scheme2Utf8PbeKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "Pkcs5Scheme2Utf8PbeKey", feature = "Org+BouncyCastle+Cms+Pkcs5Scheme2Utf8PbeKey")]
    class Pkcs5Scheme2Utf8PbeKey: crate::Org::BouncyCastle::Cms::CmsPbeKey {
        methods {
            virtual(4) fn GetEncoded(algorithmOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            ctor fn New_Il2CppArray_AlgorithmIdentifier3(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Il2CppArray_Il2CppArray_i32_2(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            ctor fn New_Il2CppString_AlgorithmIdentifier1(password: __il::Gc<__il::Il2CppString>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Il2CppString_Il2CppArray_i32_0(password: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            inst fn _ctor_Il2CppArray_AlgorithmIdentifier3(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray_i32_2(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
            inst fn _ctor_Il2CppString_AlgorithmIdentifier1(password: __il::Gc<__il::Il2CppString>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_0(password: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
        }
    }
}
