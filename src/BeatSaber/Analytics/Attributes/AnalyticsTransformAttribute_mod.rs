use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Attributes+AnalyticsTransformAttribute")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Attributes", "AnalyticsTransformAttribute", feature = "BeatSaber+Analytics+Attributes+AnalyticsTransformAttribute")]
    class AnalyticsTransformAttribute: crate::System::Attribute {
        fields {
            pub _MethodName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(methodName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(methodName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
