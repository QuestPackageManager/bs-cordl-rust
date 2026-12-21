use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+JsonExtension+Vector3Converter")]
cordl_type! {
    #[il2cpp("BGLib.JsonExtension", "Vector3Converter", feature = "BGLib+JsonExtension+Vector3Converter")]
    class Vector3Converter: crate::Newtonsoft::Json::JsonConverter_1<crate::UnityEngine::Vector3> {
        methods {
            ctor fn New();
            virtual(10) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: crate::UnityEngine::Vector3, hasExistingValue: bool, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> crate::UnityEngine::Vector3;
            virtual(9) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: crate::UnityEngine::Vector3, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
