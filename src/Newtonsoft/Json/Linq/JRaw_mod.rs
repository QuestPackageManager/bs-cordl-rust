use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JRaw")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JRaw", feature = "Newtonsoft+Json+Linq+JRaw")]
    class JRaw: crate::Newtonsoft::Json::Linq::JValue {
        methods {
            virtual(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            static fn Create(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>;
            static fn CreateAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Newtonsoft::Json::Linq::JRaw>>>;
            ctor fn New_Il2CppObject2(rawJson: __il::Gc<__il::Il2CppObject>);
            ctor fn New_JRaw0(other: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>);
            ctor fn New_JRaw_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            inst fn _ctor_Il2CppObject2(rawJson: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_JRaw0(other: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>) = ".ctor";
            inst fn _ctor_JRaw_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
        }
    }
}
