use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConverterCollection")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConverterCollection", feature = "Newtonsoft+Json+JsonConverterCollection")]
    class JsonConverterCollection: crate::System::Collections::ObjectModel::Collection_1<__il::Gc<crate::Newtonsoft::Json::JsonConverter>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
