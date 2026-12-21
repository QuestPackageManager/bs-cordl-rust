use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SerializedDictionaryDebugView_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SerializedDictionaryDebugView`2", feature = "UnityEngine+Rendering+SerializedDictionaryDebugView_2")]
    class SerializedDictionaryDebugView_2<K, V>: __il::Il2CppObject {
        fields {
            pub dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<K, V>>,
        }
        methods {
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<K, V>>);
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<K, V>>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<K, V>>>;
        }
    }
}
