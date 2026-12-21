use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IsoDateTimeConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IsoDateTimeConverter", feature = "Newtonsoft+Json+Converters+IsoDateTimeConverter")]
    class IsoDateTimeConverter: crate::Newtonsoft::Json::Converters::DateTimeConverterBase {
        fields {
            pub _dateTimeStyles: crate::System::Globalization::DateTimeStyles,
            pub _dateTimeFormat: __il::Gc<__il::Il2CppString>,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
        }
        consts {
            DefaultDateTimeFormat: &'static str = "yyyy\\'-\\'MM\\'-\\'dd\\'T\\'HH\\':\\'mm\\':\\'ss.FFFFFFFK";
        }
        methods {
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
            inst fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_DateTimeFormat() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateTimeStyles() -> crate::System::Globalization::DateTimeStyles;
            inst fn set_Culture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_DateTimeFormat(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DateTimeStyles(value: crate::System::Globalization::DateTimeStyles);
        }
    }
}
