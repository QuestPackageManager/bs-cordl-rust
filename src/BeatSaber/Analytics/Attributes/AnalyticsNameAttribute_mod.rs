use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Attributes+AnalyticsNameAttribute")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Attributes", "AnalyticsNameAttribute", feature = "BeatSaber+Analytics+Attributes+AnalyticsNameAttribute")]
    class AnalyticsNameAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
