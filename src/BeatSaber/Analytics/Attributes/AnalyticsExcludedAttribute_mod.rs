use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Attributes+AnalyticsExcludedAttribute")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Attributes", "AnalyticsExcludedAttribute", feature = "BeatSaber+Analytics+Attributes+AnalyticsExcludedAttribute")]
    class AnalyticsExcludedAttribute: crate::System::Attribute {
        fields {
            pub _Reason_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(reason: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(reason: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Reason() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
