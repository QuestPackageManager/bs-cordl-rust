use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsMac", feature = "Org+BouncyCastle+Crypto+Tls+TlsMac")]
    class TlsMac: __il::Il2CppObject {
        fields {
            pub context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub secret: __il::Gc<__il::Il2CppArray<u8>>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub digestBlockSize: i32,
            pub digestOverhead: i32,
            pub macLength: i32,
        }
        methods {
            virtual(6) fn CalculateMac(seqNo: i64, _cordl_type: u8, message: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn CalculateMacConstantTime(seqNo: i64, _cordl_type: u8, message: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32, fullLength: i32, dummyData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetDigestBlockCount(inputLength: i32) -> i32;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32);
            virtual(9) fn Truncate(bs: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) = ".ctor";
            virtual(4) fn get_MacSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn get_Size() -> i32;
        }
    }
}
