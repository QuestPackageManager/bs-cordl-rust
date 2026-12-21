use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+HkdfParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "HkdfParameters", feature = "Org+BouncyCastle+Crypto+Parameters+HkdfParameters")]
    class HkdfParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub ikm: __il::Gc<__il::Il2CppArray<u8>>,
            pub skipExpand: bool,
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub info: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn DefaultParameters(ikm: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::HkdfParameters>;
            virtual(4) fn GetIkm() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn GetInfo() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray1(ikm: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, info: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool_Il2CppArray0(ikm: __il::Gc<__il::Il2CppArray<u8>>, skip: bool, salt: __il::Gc<__il::Il2CppArray<u8>>, info: __il::Gc<__il::Il2CppArray<u8>>);
            static fn SkipExtractParameters(ikm: __il::Gc<__il::Il2CppArray<u8>>, info: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::HkdfParameters>;
            inst fn _ctor_Il2CppArray1(ikm: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, info: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(ikm: __il::Gc<__il::Il2CppArray<u8>>, skip: bool, salt: __il::Gc<__il::Il2CppArray<u8>>, info: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_SkipExtract() -> bool;
        }
    }
}
