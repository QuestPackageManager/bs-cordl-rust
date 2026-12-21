use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCachePolicy")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCachePolicy", feature = "System+Net+Cache+RequestCachePolicy")]
    class RequestCachePolicy: __il::Il2CppObject {
        fields {
            pub m_Level: crate::System::Net::Cache::RequestCacheLevel,
        }
        methods {
            ctor fn New(level: crate::System::Net::Cache::RequestCacheLevel);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(level: crate::System::Net::Cache::RequestCacheLevel) = ".ctor";
            inst fn get_Level() -> crate::System::Net::Cache::RequestCacheLevel;
        }
    }
}
