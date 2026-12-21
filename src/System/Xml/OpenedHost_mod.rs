use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+OpenedHost")]
cordl_type! {
    #[il2cpp("System.Xml", "OpenedHost", feature = "System+Xml+OpenedHost")]
    class OpenedHost: __il::Il2CppObject {
        fields {
            pub nonCachedConnectionsCount: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
