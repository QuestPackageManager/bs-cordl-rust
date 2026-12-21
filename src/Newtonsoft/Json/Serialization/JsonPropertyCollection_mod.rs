use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonPropertyCollection")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonPropertyCollection", feature = "Newtonsoft+Json+Serialization+JsonPropertyCollection")]
    class JsonPropertyCollection: crate::System::Collections::ObjectModel::KeyedCollection_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>> {
        fields {
            pub _type: __il::Gc<crate::System::Type>,
            pub _list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>>>,
        }
        methods {
            inst fn AddProperty(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>);
            inst fn GetClosestMatchProperty(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>;
            virtual(39) fn GetKeyForItem(item: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetProperty(propertyName: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn TryGetProperty(key: __il::Gc<__il::Il2CppString>, item: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>>) -> bool;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
