use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+ConcreteListConverter_2")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "ConcreteListConverter`2", feature = "OculusStudios+GraphQL+Client+ConcreteListConverter_2")]
    class ConcreteListConverter_2<I, T>: crate::Newtonsoft::Json::JsonConverter {
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
