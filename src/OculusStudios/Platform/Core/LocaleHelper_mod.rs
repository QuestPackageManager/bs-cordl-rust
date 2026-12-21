use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+LocaleHelper")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "LocaleHelper", feature = "OculusStudios+Platform+Core+LocaleHelper")]
    class LocaleHelper: __il::Il2CppObject {
        methods {
            static fn GetSystemLocale() -> __il::Gc<__il::Il2CppString>;
            static fn ToLocale(lang: crate::UnityEngine::SystemLanguage) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
