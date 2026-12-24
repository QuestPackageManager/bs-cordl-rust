use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableHashSetBase")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableHashSetBase", feature = "BGLib+UnityExtension+SerializableHashSetBase")]
    class SerializableHashSetBase: __il::Il2CppObject, contract = SerializableHashSetBase_Methods {
        types {
            #[cfg(feature = "BGLib+UnityExtension+SerializableHashSetBase+HashSet_1")]
            pub HashSet_1<TValue> = crate::BGLib::UnityExtension::SerializableHashSetBase_HashSet_1<TValue>;
            #[cfg(feature = "BGLib+UnityExtension+SerializableHashSetBase+Storage")]
            pub Storage = crate::BGLib::UnityExtension::SerializableHashSetBase_Storage;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableHashSetBase+HashSet_1")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableHashSetBase/HashSet`1", feature = "BGLib+UnityExtension+SerializableHashSetBase+HashSet_1")]
    class SerializableHashSetBase_HashSet_1<TValue>: crate::System::Collections::Generic::HashSet_1<TValue> {
        methods {
            ctor fn New_0();
            ctor fn New_ISet_1_1(set: __il::Gc<crate::System::Collections::Generic::ISet_1<TValue>>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ISet_1_1(set: __il::Gc<crate::System::Collections::Generic::ISet_1<TValue>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableHashSetBase+Storage")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableHashSetBase/Storage", feature = "BGLib+UnityExtension+SerializableHashSetBase+Storage")]
    class SerializableHashSetBase_Storage: __il::Il2CppObject, contract = SerializableHashSetBase_Storage_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
