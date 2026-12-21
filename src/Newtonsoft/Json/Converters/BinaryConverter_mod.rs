use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+BinaryConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "BinaryConverter", feature = "Newtonsoft+Json+Converters+BinaryConverter")]
    class BinaryConverter: crate::Newtonsoft::Json::JsonConverter {
        consts {
            BinaryToArrayName: &'static str = "ToArray";
            BinaryTypeName: &'static str = "System.Data.Linq.Binary";
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            static fn EnsureReflectionObject(t: __il::Gc<crate::System::Type>);
            inst fn GetByteArray(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn ReadByteArray(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
