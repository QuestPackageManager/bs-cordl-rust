use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCachingSectionInternal")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCachingSectionInternal", feature = "System+Net+Cache+RequestCachingSectionInternal")]
    class RequestCachingSectionInternal: __il::Il2CppObject {
        fields {
            pub DisableAllCaching: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
