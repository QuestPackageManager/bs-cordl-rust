use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SerializedDictionary_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SerializedDictionary`2", feature = "UnityEngine+Rendering+SerializedDictionary_2")]
    class SerializedDictionary_2<K, V>: crate::UnityEngine::Rendering::SerializedDictionary_4<K, V, K, V> {
        methods {
            virtual(50) fn DeserializeKey(key: K) -> K;
            virtual(51) fn DeserializeValue(val: V) -> V;
            ctor fn New();
            virtual(48) fn SerializeKey(key: K) -> K;
            virtual(49) fn SerializeValue(val: V) -> V;
            inst fn _ctor() = ".ctor";
        }
    }
}
