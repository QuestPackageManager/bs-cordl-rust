use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ListPair_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ListPair`2", feature = "Unity+Collections+ListPair_2")]
    struct ListPair_2<Key, Value> {
        fields {
            pub key: Key,
            pub value: Value,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(k: Key, v: Value) = ".ctor";
        }
    }
}
