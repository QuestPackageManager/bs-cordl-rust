use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SecretKeyPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SecretKeyPacket", feature = "Org+BouncyCastle+Bcpg+SecretKeyPacket")]
    class SecretKeyPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>,
            pub secKeyData: __il::Gc<__il::Il2CppArray<u8>>,
            pub s2kUsage: i32,
            pub encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag,
            pub s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            UsageChecksum: i32 = 255i32;
            UsageNone: i32 = 0i32;
            UsageSha1: i32 = 254i32;
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetEncodedContents() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSecretKeyData() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_PublicKeyPacket_SymmetricKeyAlgorithmTag_S2k_Il2CppArray_Il2CppArray1(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_PublicKeyPacket_SymmetricKeyAlgorithmTag_i32_S2k_Il2CppArray_Il2CppArray2(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2kUsage: i32, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_SymmetricKeyAlgorithmTag_S2k_Il2CppArray_Il2CppArray1(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_SymmetricKeyAlgorithmTag_i32_S2k_Il2CppArray_Il2CppArray2(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2kUsage: i32, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_EncAlgorithm() -> crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag;
            inst fn get_PublicKeyPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>;
            inst fn get_S2k() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>;
            inst fn get_S2kUsage() -> i32;
        }
    }
}
