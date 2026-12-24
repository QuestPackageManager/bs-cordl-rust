use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsPskIdentity")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsPskIdentity", feature = "Org+BouncyCastle+Crypto+Tls+TlsPskIdentity")]
    interface TlsPskIdentity, contract = TlsPskIdentity_Methods {
        methods {
            virtual(3) fn GetPsk() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetPskIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn NotifyIdentityHint(psk_identity_hint: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(0) fn SkipIdentityHint();
        }
    }
}
