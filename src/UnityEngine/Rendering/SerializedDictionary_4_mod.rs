use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SerializedDictionary_4")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SerializedDictionary`4", feature = "UnityEngine+Rendering+SerializedDictionary_4")]
    class SerializedDictionary_4<K, V, SK, SV>: crate::System::Collections::Generic::Dictionary_2<K, V>, contract = SerializedDictionary_4_Methods {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Keys: __il::Gc<crate::System::Collections::Generic::List_1<SK>>,
            pub m_Values: __il::Gc<crate::System::Collections::Generic::List_1<SV>>,
        }
        methods {
            abstract(50) fn DeserializeKey(serializedKey: SK) -> K;
            abstract(51) fn DeserializeValue(serializedValue: SV) -> V;
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            abstract(48) fn SerializeKey(key: K) -> SK;
            abstract(49) fn SerializeValue(value: V) -> SV;
            inst fn _ctor() = ".ctor";
        }
    }
}
