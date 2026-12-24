use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+PemUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "PemUtilities", feature = "Org+BouncyCastle+OpenSsl+PemUtilities")]
    class PemUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+OpenSsl+PemUtilities+PemBaseAlg")]
            pub PemBaseAlg = crate::Org::BouncyCastle::OpenSsl::PemUtilities_PemBaseAlg;
            #[cfg(feature = "Org+BouncyCastle+OpenSsl+PemUtilities+PemMode")]
            pub PemMode = crate::Org::BouncyCastle::OpenSsl::PemUtilities_PemMode;
        }
        methods {
            static fn Crypt(encrypt: bool, bytes: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, dekAlgName: __il::Gc<__il::Il2CppString>, iv: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetCipherParameters(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, baseAlg: crate::Org::BouncyCastle::OpenSsl::PemUtilities_PemBaseAlg, salt: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            ctor fn New();
            static fn ParseDekAlgName(dekAlgName: __il::Gc<__il::Il2CppString>, baseAlg: __il::ByRefMut<crate::Org::BouncyCastle::OpenSsl::PemUtilities_PemBaseAlg>, mode: __il::ByRefMut<crate::Org::BouncyCastle::OpenSsl::PemUtilities_PemMode>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+PemUtilities+PemBaseAlg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "PemUtilities/PemBaseAlg")]
    enum PemUtilities_PemBaseAlg: i32 {
        AES_128 = 0i32,
        AES_192 = 1i32,
        AES_256 = 2i32,
        BF = 3i32,
        DES = 4i32,
        DES_EDE = 5i32,
        DES_EDE3 = 6i32,
        RC2 = 7i32,
        RC2_40 = 8i32,
        RC2_64 = 9i32,
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+PemUtilities+PemMode")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "PemUtilities/PemMode")]
    enum PemUtilities_PemMode: i32 {
        CBC = 0i32,
        CFB = 1i32,
        ECB = 2i32,
        OFB = 3i32,
    }
}
