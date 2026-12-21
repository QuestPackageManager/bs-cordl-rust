use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCacheProtocol")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCacheProtocol", feature = "System+Net+Cache+RequestCacheProtocol")]
    class RequestCacheProtocol: __il::Il2CppObject {
        methods {
            ctor fn New(arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
