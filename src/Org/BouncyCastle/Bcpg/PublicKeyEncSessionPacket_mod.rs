use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyEncSessionPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "PublicKeyEncSessionPacket", feature = "Org+BouncyCastle+Bcpg+PublicKeyEncSessionPacket")]
    class PublicKeyEncSessionPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub version: i32,
            pub keyId: i64,
            pub algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetEncSessionKey() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_i64_PublicKeyAlgorithmTag_Il2CppArray1(keyId: i64, algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_i64_PublicKeyAlgorithmTag_Il2CppArray1(keyId: i64, algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>) = ".ctor";
            inst fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_KeyId() -> i64;
            inst fn get_Version() -> i32;
        }
    }
}
