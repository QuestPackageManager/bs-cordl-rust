use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConfigSerializer")]
cordl_type! {
    #[il2cpp("", "ConfigSerializer", feature = "ConfigSerializer")]
    class ConfigSerializer: __il::Il2CppObject {
        methods {
            static fn LoadConfig(config: __il::Gc<__il::Il2CppObject>, filePath: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            static fn SaveConfig(config: __il::Gc<__il::Il2CppObject>, filePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
