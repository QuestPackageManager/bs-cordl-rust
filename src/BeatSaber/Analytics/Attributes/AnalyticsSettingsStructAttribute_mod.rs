use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Attributes+AnalyticsSettingsStructAttribute")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Attributes", "AnalyticsSettingsStructAttribute", feature = "BeatSaber+Analytics+Attributes+AnalyticsSettingsStructAttribute")]
    class AnalyticsSettingsStructAttribute: crate::System::Attribute {
        fields {
            pub _Category_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(category: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(category: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Category() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
