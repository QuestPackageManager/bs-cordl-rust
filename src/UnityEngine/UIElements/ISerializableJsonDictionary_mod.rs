use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ISerializableJsonDictionary")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ISerializableJsonDictionary", feature = "UnityEngine+UIElements+ISerializableJsonDictionary")]
    interface ISerializableJsonDictionary, contract = ISerializableJsonDictionary_Methods {
        methods {
            virtual(3) fn ContainsKey(key: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(1) fn Get<T>(key: __il::Gc<__il::Il2CppString>) -> T;
            virtual(2) fn Overwrite(obj: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppString>);
            virtual(0) fn Set<T>(key: __il::Gc<__il::Il2CppString>, value: T);
        }
    }
}
