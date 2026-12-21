use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionary_2")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionary`2", feature = "BGLib+UnityExtension+SerializableDictionary_2")]
    class SerializableDictionary_2<TKey, TValue>: crate::BGLib::UnityExtension::SerializableDictionaryBase_3<TKey, TValue, TValue> {
        methods {
            virtual(41) fn GetValue(storage: __il::Gc<__il::Il2CppArray<TValue>>, i: i32) -> TValue;
            ctor fn New_0();
            ctor fn New_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(40) fn SetValue(storage: __il::Gc<__il::Il2CppArray<TValue>>, i: i32, value: TValue);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
