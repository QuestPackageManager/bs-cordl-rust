use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlagsEnabledQuery")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureFlagsEnabledQuery", feature = "BeatSaber+FeatureFlags+FeatureFlagsEnabledQuery")]
    class FeatureFlagsEnabledQuery: crate::OculusStudios::GraphQL::Client::QueryRequest {
        methods {
            static fn CreateQuery(features: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Main::GraphQL::Queries::FeatureFlagsEnabled>;
            virtual(6) fn GetFailureHandlingMethod() -> crate::OculusStudios::GraphQL::ClientInterface::FailureHandlingMethod;
            ctor fn New(features: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(features: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
