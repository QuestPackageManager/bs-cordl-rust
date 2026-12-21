use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+NameCache")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "NameCache", feature = "System+Runtime+Serialization+Formatters+Binary+NameCache")]
    class NameCache: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetCachedValue(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn SetCachedValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
