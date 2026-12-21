use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformUserAuthTokenData")]
cordl_type! {
    #[il2cpp("", "PlatformUserAuthTokenData", feature = "PlatformUserAuthTokenData")]
    class PlatformUserAuthTokenData: __il::Il2CppObject {
        fields {
            pub _token_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _validPlatformEnvironment_k__BackingField: crate::GlobalNamespace::PlatformEnvironment,
        }
        methods {
            ctor fn New(token: __il::Gc<__il::Il2CppString>, validPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment);
            inst fn _ctor(token: __il::Gc<__il::Il2CppString>, validPlatformEnvironment: crate::GlobalNamespace::PlatformEnvironment) = ".ctor";
            inst fn get_token() -> __il::Gc<__il::Il2CppString>;
            inst fn get_validPlatformEnvironment() -> crate::GlobalNamespace::PlatformEnvironment;
            inst fn set_token(value: __il::Gc<__il::Il2CppString>);
            inst fn set_validPlatformEnvironment(value: crate::GlobalNamespace::PlatformEnvironment);
        }
    }
}
