use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+UseSrtpData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "UseSrtpData", feature = "Org+BouncyCastle+Crypto+Tls+UseSrtpData")]
    class UseSrtpData: __il::Il2CppObject {
        fields {
            pub mProtectionProfiles: __il::Gc<__il::Il2CppArray<i32>>,
            pub mMki: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(protectionProfiles: __il::Gc<__il::Il2CppArray<i32>>, mki: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(protectionProfiles: __il::Gc<__il::Il2CppArray<i32>>, mki: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_Mki() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_ProtectionProfiles() -> __il::Gc<__il::Il2CppArray<i32>>;
        }
    }
}
