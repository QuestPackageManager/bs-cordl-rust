use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+DateTimeConverterBase")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "DateTimeConverterBase", feature = "Newtonsoft+Json+Converters+DateTimeConverterBase")]
    class DateTimeConverterBase: crate::Newtonsoft::Json::JsonConverter, contract = DateTimeConverterBase_Methods {
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
