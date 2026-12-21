use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AppInit+MetaApiUserAgentProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AppInit", "MetaApiUserAgentProvider", feature = "BeatSaber+AppInit+MetaApiUserAgentProvider")]
    class MetaApiUserAgentProvider: crate::OculusStudios::MetaNetworking::Utils::MetaApiUserAgentProviderBase {
        fields {
            pub _baseUserAgent: __il::Gc<__il::Il2CppString>,
            pub _appVersion: __il::Gc<__il::Il2CppString>,
            pub _buildVersion: __il::Gc<__il::Il2CppString>,
            pub _systemName: __il::Gc<__il::Il2CppString>,
            pub _systemVersion: __il::Gc<__il::Il2CppString>,
            pub _device: __il::Gc<__il::Il2CppString>,
            pub _locale: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kAppName: &'static str = "BeatSaber";
        }
        methods {
            ctor fn New();
            inst fn Rebuild();
            inst fn SetLocale(locale: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
