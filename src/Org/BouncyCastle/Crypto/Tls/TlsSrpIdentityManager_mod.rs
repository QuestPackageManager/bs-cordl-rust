use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSrpIdentityManager")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSrpIdentityManager", feature = "Org+BouncyCastle+Crypto+Tls+TlsSrpIdentityManager")]
    interface TlsSrpIdentityManager, contract = TlsSrpIdentityManager_Methods {
        methods {
            virtual(0) fn GetLoginParameters(identity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpLoginParameters>;
        }
    }
}
