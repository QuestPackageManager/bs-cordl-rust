use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsPbeKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsPbeKey", feature = "Org+BouncyCastle+Cms+CmsPbeKey")]
    class CmsPbeKey: __il::Il2CppObject, contract = CmsPbeKey_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub iterationCount: i32,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            abstract(4) fn GetEncoded_Il2CppString1(algorithmOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter> = "GetEncoded";
            inst fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray_AlgorithmIdentifier3(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Il2CppArray_Il2CppArray_i32_2(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            ctor fn New_Il2CppString_AlgorithmIdentifier1(password: __il::Gc<__il::Il2CppString>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Il2CppString_Il2CppArray_i32_0(password: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            inst fn _ctor_Il2CppArray_AlgorithmIdentifier3(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray_i32_2(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
            inst fn _ctor_Il2CppString_AlgorithmIdentifier1(password: __il::Gc<__il::Il2CppString>, keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_0(password: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IterationCount() -> i32;
            inst fn get_Password() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Salt() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
