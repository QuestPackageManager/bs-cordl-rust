use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+WebRequestUtils")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "WebRequestUtils", feature = "UnityEngineInternal+WebRequestUtils")]
    class WebRequestUtils: __il::Il2CppObject {
        methods {
            static fn MakeInitialUrl(targetUrl: __il::Gc<__il::Il2CppString>, localUrl: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn MakeUriString(targetUri: __il::Gc<crate::System::Uri>, targetUrl: __il::Gc<__il::Il2CppString>, prependProtocol: bool) -> __il::Gc<__il::Il2CppString>;
            static fn RedirectTo(baseUri: __il::Gc<__il::Il2CppString>, redirectUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn URLDecode(encoded: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
