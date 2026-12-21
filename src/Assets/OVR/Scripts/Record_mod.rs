use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Assets+OVR+Scripts+Record")]
cordl_type! {
    #[il2cpp("Assets.OVR.Scripts", "Record", feature = "Assets+OVR+Scripts+Record")]
    class Record: __il::Il2CppObject {
        fields {
            pub sortOrder: i32,
            pub category: __il::Gc<__il::Il2CppString>,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(order: i32, cat: __il::Gc<__il::Il2CppString>, msg: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
