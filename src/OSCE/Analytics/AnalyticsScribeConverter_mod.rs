use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+AnalyticsScribeConverter")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "AnalyticsScribeConverter", feature = "OSCE+Analytics+AnalyticsScribeConverter")]
    class AnalyticsScribeConverter: crate::Newtonsoft::Json::JsonConverter {
        methods {
            inst fn CacheAndWriteTypePropertiesForType(baseAnalyticsEvent: __il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>, typesForScribeObject: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, scribeTypeString: __il::Gc<__il::Il2CppString>, writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
