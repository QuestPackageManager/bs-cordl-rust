use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsPskIdentityManager")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsPskIdentityManager", feature = "Org+BouncyCastle+Crypto+Tls+TlsPskIdentityManager")]
    interface TlsPskIdentityManager, contract = TlsPskIdentityManager_Methods {
        methods {
            virtual(0) fn GetHint() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn GetPsk(identity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
