use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SecretSubkeyPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SecretSubkeyPacket", feature = "Org+BouncyCastle+Bcpg+SecretSubkeyPacket")]
    class SecretSubkeyPacket: crate::Org::BouncyCastle::Bcpg::SecretKeyPacket {
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_PublicKeyPacket_SymmetricKeyAlgorithmTag_S2k_Il2CppArray_Il2CppArray1(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_PublicKeyPacket_SymmetricKeyAlgorithmTag_i32_S2k_Il2CppArray_Il2CppArray2(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2kUsage: i32, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_SymmetricKeyAlgorithmTag_S2k_Il2CppArray_Il2CppArray1(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_SymmetricKeyAlgorithmTag_i32_S2k_Il2CppArray_Il2CppArray2(pubKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2kUsage: i32, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, iv: __il::Gc<__il::Il2CppArray<u8>>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
