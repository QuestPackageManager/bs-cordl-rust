use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCacheBinding")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCacheBinding", feature = "System+Net+Cache+RequestCacheBinding")]
    class RequestCacheBinding: __il::Il2CppObject {
        fields {
            pub m_RequestCache: __il::Gc<crate::System::Net::Cache::RequestCache>,
            pub m_CacheValidator: __il::Gc<crate::System::Net::Cache::RequestCacheValidator>,
            pub m_Policy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>,
        }
        methods {
            ctor fn New(requestCache: __il::Gc<crate::System::Net::Cache::RequestCache>, cacheValidator: __il::Gc<crate::System::Net::Cache::RequestCacheValidator>, policy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>);
            inst fn _ctor(requestCache: __il::Gc<crate::System::Net::Cache::RequestCache>, cacheValidator: __il::Gc<crate::System::Net::Cache::RequestCacheValidator>, policy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>) = ".ctor";
            inst fn get_Cache() -> __il::Gc<crate::System::Net::Cache::RequestCache>;
            inst fn get_Policy() -> __il::Gc<crate::System::Net::Cache::RequestCachePolicy>;
            inst fn get_Validator() -> __il::Gc<crate::System::Net::Cache::RequestCacheValidator>;
        }
    }
}
