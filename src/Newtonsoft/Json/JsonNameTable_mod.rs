use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonNameTable")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonNameTable", feature = "Newtonsoft+Json+JsonNameTable")]
    class JsonNameTable: __il::Il2CppObject, contract = JsonNameTable_Methods {
        methods {
            abstract(4) fn Get(key: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
