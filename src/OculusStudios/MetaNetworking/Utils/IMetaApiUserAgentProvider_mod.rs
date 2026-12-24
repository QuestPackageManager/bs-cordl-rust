use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+MetaNetworking+Utils+IMetaApiUserAgentProvider")]
cordl_type! {
    #[il2cpp("OculusStudios.MetaNetworking.Utils", "IMetaApiUserAgentProvider", feature = "OculusStudios+MetaNetworking+Utils+IMetaApiUserAgentProvider")]
    interface IMetaApiUserAgentProvider, contract = IMetaApiUserAgentProvider_Methods {
        methods {
            virtual(3) fn SetHeader_HttpRequestHeaders0(headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>) = "SetHeader";
            virtual(4) fn SetHeader_IDictionary_2_1(headers: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) = "SetHeader";
            virtual(1) fn add_userAgentDidChangeEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn get_userAgent() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn remove_userAgentDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
