use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+BasicTlsPskIdentity")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "BasicTlsPskIdentity", feature = "Org+BouncyCastle+Crypto+Tls+BasicTlsPskIdentity")]
    class BasicTlsPskIdentity: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsPskIdentity,
        }
        fields {
            pub mIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPsk: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(11) fn GetPsk() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetPskIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray0(identity: __il::Gc<__il::Il2CppArray<u8>>, psk: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString1(identity: __il::Gc<__il::Il2CppString>, psk: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn NotifyIdentityHint(psk_identity_hint: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(8) fn SkipIdentityHint();
            inst fn _ctor_Il2CppArray0(identity: __il::Gc<__il::Il2CppArray<u8>>, psk: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString1(identity: __il::Gc<__il::Il2CppString>, psk: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
