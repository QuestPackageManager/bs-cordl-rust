use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+KeyValuePair")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "KeyValuePair", feature = "System+Collections+Generic+KeyValuePair")]
    class KeyValuePair: __il::Il2CppObject {
        methods {
            static fn PairToString(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
