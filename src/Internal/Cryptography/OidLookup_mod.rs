use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Cryptography+OidLookup")]
cordl_type! {
    #[il2cpp("Internal.Cryptography", "OidLookup", feature = "Internal+Cryptography+OidLookup")]
    class OidLookup: __il::Il2CppObject {
        methods {
            static fn NativeFriendlyNameToOid(friendlyName: __il::Gc<__il::Il2CppString>, oidGroup: crate::System::Security::Cryptography::OidGroup, fallBackToAllGroups: bool) -> __il::Gc<__il::Il2CppString>;
            static fn NativeOidToFriendlyName(oid: __il::Gc<__il::Il2CppString>, oidGroup: crate::System::Security::Cryptography::OidGroup, fallBackToAllGroups: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ShouldUseCache(oidGroup: crate::System::Security::Cryptography::OidGroup) -> bool;
            static fn ToFriendlyName(oid: __il::Gc<__il::Il2CppString>, oidGroup: crate::System::Security::Cryptography::OidGroup, fallBackToAllGroups: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ToOid(friendlyName: __il::Gc<__il::Il2CppString>, oidGroup: crate::System::Security::Cryptography::OidGroup, fallBackToAllGroups: bool) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
