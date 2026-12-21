use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Lock")]
cordl_type! {
    #[il2cpp("System.Threading", "Lock", feature = "System+Threading+Lock")]
    class Lock: __il::Il2CppObject {
        fields {
            pub _lock: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Acquire();
            ctor fn New();
            inst fn Release();
            inst fn _ctor() = ".ctor";
        }
    }
}
