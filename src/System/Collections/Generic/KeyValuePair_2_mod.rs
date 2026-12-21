use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+KeyValuePair_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "KeyValuePair`2", feature = "System+Collections+Generic+KeyValuePair_2")]
    struct KeyValuePair_2<TKey, TValue> {
        fields {
            pub key: TKey,
            pub value: TValue,
        }
        methods {
            inst fn Deconstruct(key: __il::ByRefMut<TKey>, value: __il::ByRefMut<TValue>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(key: TKey, value: TValue) = ".ctor";
            inst fn get_Key() -> TKey;
            inst fn get_Value() -> TValue;
        }
    }
}
