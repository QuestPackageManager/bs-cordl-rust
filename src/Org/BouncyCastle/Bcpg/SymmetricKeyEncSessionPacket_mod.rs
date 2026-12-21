use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SymmetricKeyEncSessionPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SymmetricKeyEncSessionPacket", feature = "Org+BouncyCastle+Bcpg+SymmetricKeyEncSessionPacket")]
    class SymmetricKeyEncSessionPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub version: i32,
            pub encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag,
            pub s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>,
            pub secKeyData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetSecKeyData() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_SymmetricKeyAlgorithmTag_S2k_Il2CppArray1(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_SymmetricKeyAlgorithmTag_S2k_Il2CppArray1(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, secKeyData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_EncAlgorithm() -> crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag;
            inst fn get_S2k() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>;
            inst fn get_Version() -> i32;
        }
    }
}
