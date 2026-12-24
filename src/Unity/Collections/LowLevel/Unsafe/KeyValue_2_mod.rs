use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+KeyValue_2")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "KeyValue`2", feature = "Unity+Collections+LowLevel+Unsafe+KeyValue_2")]
    struct KeyValue_2<TKey, TValue> {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
            pub m_Next: i32,
        }
        methods {
            inst fn GetKeyValue(key: __il::ByRefMut<TKey>, value: __il::ByRefMut<TValue>) -> bool;
            inst fn get_Key() -> TKey;
            static fn get_Null() -> crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>;
            inst fn get_Value() -> TValue as __il::ByRefMut<TValue>;
        }
    }
}
