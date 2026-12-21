use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonISerializableContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonISerializableContract", feature = "Newtonsoft+Json+Serialization+JsonISerializableContract")]
    class JsonISerializableContract: crate::Newtonsoft::Json::Serialization::JsonContainerContract {
        fields {
            pub _ISerializableCreator_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ISerializableCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn set_ISerializableCreator(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
