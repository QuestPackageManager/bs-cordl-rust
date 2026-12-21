use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+JsonExtension+ColorConverter")]
cordl_type! {
    #[il2cpp("BGLib.JsonExtension", "ColorConverter", feature = "BGLib+JsonExtension+ColorConverter")]
    class ColorConverter: crate::Newtonsoft::Json::JsonConverter_1<crate::UnityEngine::Color> {
        methods {
            ctor fn New();
            virtual(10) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: crate::UnityEngine::Color, hasExistingValue: bool, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> crate::UnityEngine::Color;
            virtual(9) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: crate::UnityEngine::Color, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
