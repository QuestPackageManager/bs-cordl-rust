use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+S2k")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "S2k", feature = "Org+BouncyCastle+Bcpg+S2k")]
    class S2k: crate::Org::BouncyCastle::Bcpg::BcpgObject {
        fields {
            pub _cordl_type: i32,
            pub algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
            pub itCount: i32,
            pub protectionMode: i32,
        }
        consts {
            ExpBias: i32 = 6i32;
            GnuDummyS2K: i32 = 101i32;
            GnuProtectionModeDivertToCard: i32 = 2i32;
            GnuProtectionModeNoPrivateKey: i32 = 1i32;
            Salted: i32 = 1i32;
            SaltedAndIterated: i32 = 3i32;
            Simple: i32 = 0i32;
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(8) fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetIterationCount() -> i64;
            ctor fn New_HashAlgorithmTag1(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            ctor fn New_HashAlgorithmTag_Il2CppArray2(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_HashAlgorithmTag_Il2CppArray_i32_3(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>, itCount: i32);
            ctor fn New_Stream0(inStr: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_HashAlgorithmTag1(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) = ".ctor";
            inst fn _ctor_HashAlgorithmTag_Il2CppArray2(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_HashAlgorithmTag_Il2CppArray_i32_3(algorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, iv: __il::Gc<__il::Il2CppArray<u8>>, itCount: i32) = ".ctor";
            inst fn _ctor_Stream0(inStr: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            virtual(7) fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            virtual(9) fn get_IterationCount() -> i64;
            virtual(10) fn get_ProtectionMode() -> i32;
            virtual(6) fn get_Type() -> i32;
        }
    }
}
