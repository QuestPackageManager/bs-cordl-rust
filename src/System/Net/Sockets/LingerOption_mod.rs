use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+LingerOption")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "LingerOption", feature = "System+Net+Sockets+LingerOption")]
    class LingerOption: __il::Il2CppObject {
        fields {
            pub enabled: bool,
            pub lingerTime: i32,
        }
        methods {
            ctor fn New(enable: bool, seconds: i32);
            inst fn _ctor(enable: bool, seconds: i32) = ".ctor";
            inst fn set_Enabled(value: bool);
            inst fn set_LingerTime(value: i32);
        }
    }
}
