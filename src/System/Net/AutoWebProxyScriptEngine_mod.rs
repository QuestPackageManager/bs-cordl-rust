use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+AutoWebProxyScriptEngine")]
cordl_type! {
    #[il2cpp("System.Net", "AutoWebProxyScriptEngine", feature = "System+Net+AutoWebProxyScriptEngine")]
    class AutoWebProxyScriptEngine: __il::Il2CppObject {
        methods {
            inst fn GetProxies_ByRefMut1(destination: __il::Gc<crate::System::Uri>, proxyList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>>, syncStatus: __il::ByRefMut<i32>) -> bool = "GetProxies";
            inst fn GetProxies_Uri_ByRefMut0(destination: __il::Gc<crate::System::Uri>, proxyList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>>) -> bool = "GetProxies";
        }
    }
}
