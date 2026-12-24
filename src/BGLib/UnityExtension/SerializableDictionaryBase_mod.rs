use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionaryBase")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionaryBase", feature = "BGLib+UnityExtension+SerializableDictionaryBase")]
    class SerializableDictionaryBase: __il::Il2CppObject, contract = SerializableDictionaryBase_Methods {
        types {
            #[cfg(feature = "BGLib+UnityExtension+SerializableDictionaryBase+Dictionary_2")]
            pub Dictionary_2<TKey, TValue> = crate::BGLib::UnityExtension::SerializableDictionaryBase_Dictionary_2<TKey, TValue>;
            #[cfg(feature = "BGLib+UnityExtension+SerializableDictionaryBase+Storage")]
            pub Storage = crate::BGLib::UnityExtension::SerializableDictionaryBase_Storage;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionaryBase+Dictionary_2")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionaryBase/Dictionary`2", feature = "BGLib+UnityExtension+SerializableDictionaryBase+Dictionary_2")]
    class SerializableDictionaryBase_Dictionary_2<TKey, TValue>: crate::System::Collections::Generic::Dictionary_2<TKey, TValue> {
        methods {
            ctor fn New_0();
            ctor fn New_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionaryBase+Storage")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionaryBase/Storage", feature = "BGLib+UnityExtension+SerializableDictionaryBase+Storage")]
    class SerializableDictionaryBase_Storage: __il::Il2CppObject, contract = SerializableDictionaryBase_Storage_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
