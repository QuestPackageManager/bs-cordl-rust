use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+MetaNetworking+Utils+MetaApiUserAgentProviderBase")]
cordl_type! {
    #[il2cpp("OculusStudios.MetaNetworking.Utils", "MetaApiUserAgentProviderBase", feature = "OculusStudios+MetaNetworking+Utils+MetaApiUserAgentProviderBase")]
    class MetaApiUserAgentProviderBase: __il::Il2CppObject, contract = MetaApiUserAgentProviderBase_Methods {
        implements {
            crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider,
        }
        fields {
            pub _userAgent: __il::Gc<__il::Il2CppString>,
            pub userAgentDidChangeEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            inst fn SetHeader_HttpRequestHeaders0(headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>) = "SetHeader";
            inst fn SetHeader_IDictionary_2_1(headers: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) = "SetHeader";
            inst fn SetUserAgent(userAgent: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn add_userAgentDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_userAgent() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_userAgentDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
