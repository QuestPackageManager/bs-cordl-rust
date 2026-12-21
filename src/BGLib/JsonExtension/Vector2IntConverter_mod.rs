use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+JsonExtension+Vector2IntConverter")]
cordl_type! {
    #[il2cpp("BGLib.JsonExtension", "Vector2IntConverter", feature = "BGLib+JsonExtension+Vector2IntConverter")]
    class Vector2IntConverter: crate::Newtonsoft::Json::JsonConverter_1<crate::UnityEngine::Vector2Int> {
        methods {
            ctor fn New();
            virtual(10) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: crate::UnityEngine::Vector2Int, hasExistingValue: bool, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> crate::UnityEngine::Vector2Int;
            virtual(9) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: crate::UnityEngine::Vector2Int, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
