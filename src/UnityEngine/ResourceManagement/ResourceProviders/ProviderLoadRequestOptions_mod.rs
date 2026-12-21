use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProviderLoadRequestOptions", feature = "UnityEngine+ResourceManagement+ResourceProviders+ProviderLoadRequestOptions")]
    class ProviderLoadRequestOptions: __il::Il2CppObject {
        fields {
            pub m_IgnoreFailures: bool,
            pub m_WebRequestTimeout: i32,
        }
        methods {
            inst fn Copy() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderLoadRequestOptions>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IgnoreFailures() -> bool;
            inst fn get_WebRequestTimeout() -> i32;
            inst fn set_IgnoreFailures(value: bool);
            inst fn set_WebRequestTimeout(value: i32);
        }
    }
}
