use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Kdf+DHKdfParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Kdf", "DHKdfParameters", feature = "Org+BouncyCastle+Crypto+Agreement+Kdf+DHKdfParameters")]
    class DHKdfParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keySize: i32,
            pub z: __il::Gc<__il::Il2CppArray<u8>>,
            pub extraInfo: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetExtraInfo() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetZ() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_DerObjectIdentifier_i32_Il2CppArray0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, z: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, z: __il::Gc<__il::Il2CppArray<u8>>, extraInfo: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_DerObjectIdentifier_i32_Il2CppArray0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, z: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray1(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32, z: __il::Gc<__il::Il2CppArray<u8>>, extraInfo: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_KeySize() -> i32;
        }
    }
}
