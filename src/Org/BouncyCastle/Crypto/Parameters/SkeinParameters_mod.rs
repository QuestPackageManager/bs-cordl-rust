use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+SkeinParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "SkeinParameters", feature = "Org+BouncyCastle+Crypto+Parameters+SkeinParameters")]
    class SkeinParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub parameters: __il::Gc<crate::System::Collections::IDictionary>,
        }
        consts {
            PARAM_TYPE_CONFIG: i32 = 4i32;
            PARAM_TYPE_KEY: i32 = 0i32;
            PARAM_TYPE_KEY_IDENTIFIER: i32 = 16i32;
            PARAM_TYPE_MESSAGE: i32 = 48i32;
            PARAM_TYPE_NONCE: i32 = 20i32;
            PARAM_TYPE_OUTPUT: i32 = 63i32;
            PARAM_TYPE_PERSONALISATION: i32 = 8i32;
            PARAM_TYPE_PUBLIC_KEY: i32 = 12i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Parameters+SkeinParameters+Builder")]
            pub Builder = crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder;
        }
        methods {
            inst fn GetKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetKeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetNonce() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetParameters() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn GetPersonalisation() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetPublicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_IDictionary1(parameters: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary1(parameters: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+SkeinParameters+Builder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "SkeinParameters/Builder", feature = "Org+BouncyCastle+Crypto+Parameters+SkeinParameters+Builder")]
    class SkeinParameters_Builder: __il::Il2CppObject {
        fields {
            pub parameters: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters>;
            ctor fn New_0();
            ctor fn New_IDictionary1(paramsMap: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_SkeinParameters2(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters>);
            inst fn Set(_cordl_type: i32, value: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder>;
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder>;
            inst fn SetKeyIdentifier(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder>;
            inst fn SetNonce(nonce: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder>;
            inst fn SetPersonalisation_DateTime_Il2CppString_Il2CppString1(date: crate::System::DateTime, emailAddress: __il::Gc<__il::Il2CppString>, distinguisher: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder> = "SetPersonalisation";
            inst fn SetPersonalisation_Il2CppArray0(personalisation: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder> = "SetPersonalisation";
            inst fn SetPublicKey(publicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters_Builder>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary1(paramsMap: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_SkeinParameters2(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters>) = ".ctor";
        }
    }
}
