use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+KeyValue_2")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "KeyValue`2", feature = "System+Runtime+Serialization+KeyValue_2")]
    struct KeyValue_2<K, V> {
        fields {
            pub key: K,
            pub value: V,
        }
        methods {
            inst fn _ctor(key: K, value: V) = ".ctor";
        }
    }
}
