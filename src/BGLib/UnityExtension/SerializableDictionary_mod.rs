use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionary")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionary", feature = "BGLib+UnityExtension+SerializableDictionary")]
    class SerializableDictionary: __il::Il2CppObject {
        types {
            #[cfg(feature = "BGLib+UnityExtension+SerializableDictionary+Storage_1")]
            pub Storage_1<T> = crate::BGLib::UnityExtension::SerializableDictionary_Storage_1<T>;
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionary+Storage_1")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionary/Storage`1", feature = "BGLib+UnityExtension+SerializableDictionary+Storage_1")]
    class SerializableDictionary_Storage_1<T>: crate::BGLib::UnityExtension::SerializableDictionaryBase_Storage {
        fields {
            pub data: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
