use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SecurityParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SecurityParameters", feature = "Org+BouncyCastle+Crypto+Tls+SecurityParameters")]
    class SecurityParameters: __il::Il2CppObject {
        fields {
            pub entity: i32,
            pub cipherSuite: i32,
            pub compressionAlgorithm: u8,
            pub prfAlgorithm: i32,
            pub verifyDataLength: i32,
            pub masterSecret: __il::Gc<__il::Il2CppArray<u8>>,
            pub clientRandom: __il::Gc<__il::Il2CppArray<u8>>,
            pub serverRandom: __il::Gc<__il::Il2CppArray<u8>>,
            pub sessionHash: __il::Gc<__il::Il2CppArray<u8>>,
            pub pskIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub srpIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub maxFragmentLength: i16,
            pub truncatedHMac: bool,
            pub encryptThenMac: bool,
            pub extendedMasterSecret: bool,
        }
        methods {
            virtual(4) fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_CipherSuite() -> i32;
            virtual(11) fn get_ClientRandom() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn get_CompressionAlgorithm() -> u8;
            virtual(5) fn get_Entity() -> i32;
            virtual(16) fn get_IsExtendedMasterSecret() -> bool;
            virtual(10) fn get_MasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn get_PrfAlgorithm() -> i32;
            virtual(14) fn get_PskIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn get_ServerRandom() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(13) fn get_SessionHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(15) fn get_SrpIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn get_VerifyDataLength() -> i32;
        }
    }
}
