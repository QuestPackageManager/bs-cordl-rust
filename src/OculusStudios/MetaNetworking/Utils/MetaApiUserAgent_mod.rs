use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+MetaNetworking+Utils+MetaApiUserAgent")]
cordl_type! {
    #[il2cpp("OculusStudios.MetaNetworking.Utils", "MetaApiUserAgent", feature = "OculusStudios+MetaNetworking+Utils+MetaApiUserAgent")]
    class MetaApiUserAgent: __il::Il2CppObject {
        consts {
            kHeaderName: &'static str = "X-APIX-User-Agent";
        }
        methods {
            static fn AppendToken(builder: __il::Gc<crate::System::Text::StringBuilder>, key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, sanitizedAgentParts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>);
            static fn Build(baseUserAgent: __il::Gc<__il::Il2CppString>, appName: __il::Gc<__il::Il2CppString>, appVersion: __il::Gc<__il::Il2CppString>, buildVersion: __il::Gc<__il::Il2CppString>, systemName: __il::Gc<__il::Il2CppString>, systemVersion: __il::Gc<__il::Il2CppString>, device: __il::Gc<__il::Il2CppString>, locale: __il::Gc<__il::Il2CppString>, sanitizedAgentParts: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>>) -> __il::Gc<__il::Il2CppString>;
            static fn IsReserved(character: __il::Il2CppChar) -> bool;
            static fn Sanitize(value: __il::Gc<__il::Il2CppString>, didStrip: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
