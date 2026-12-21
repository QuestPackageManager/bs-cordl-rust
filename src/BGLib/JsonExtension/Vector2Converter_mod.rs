use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+JsonExtension+Vector2Converter")]
cordl_type! {
    #[il2cpp("BGLib.JsonExtension", "Vector2Converter", feature = "BGLib+JsonExtension+Vector2Converter")]
    class Vector2Converter: crate::Newtonsoft::Json::JsonConverter_1<crate::UnityEngine::Vector2> {
        methods {
            ctor fn New();
            virtual(10) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: crate::UnityEngine::Vector2, hasExistingValue: bool, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> crate::UnityEngine::Vector2;
            virtual(9) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: crate::UnityEngine::Vector2, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
