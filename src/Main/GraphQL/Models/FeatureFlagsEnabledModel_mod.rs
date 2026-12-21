use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Main+GraphQL+Models+FeatureFlagsEnabledModel")]
cordl_type! {
    #[il2cpp("Main.GraphQL.Models", "FeatureFlagsEnabledModel", feature = "Main+GraphQL+Models+FeatureFlagsEnabledModel")]
    class FeatureFlagsEnabledModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _XocBeatGamesFeaturesEnabledForViewer_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Main::GraphQL::Models::FeatureFlagsEnabledModel_XocBeatGamesFeaturesEnabledForViewerModel>>>,
        }
        types {
            #[cfg(feature = "Main+GraphQL+Models+FeatureFlagsEnabledModel+XocBeatGamesFeaturesEnabledForViewerModel")]
            pub XocBeatGamesFeaturesEnabledForViewerModel = crate::Main::GraphQL::Models::FeatureFlagsEnabledModel_XocBeatGamesFeaturesEnabledForViewerModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XocBeatGamesFeaturesEnabledForViewer() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Main::GraphQL::Models::FeatureFlagsEnabledModel_XocBeatGamesFeaturesEnabledForViewerModel>>>;
            inst fn set_XocBeatGamesFeaturesEnabledForViewer(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Main::GraphQL::Models::FeatureFlagsEnabledModel_XocBeatGamesFeaturesEnabledForViewerModel>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Main+GraphQL+Models+FeatureFlagsEnabledModel+XocBeatGamesFeaturesEnabledForViewerModel"
)]
cordl_type! {
    #[il2cpp("Main.GraphQL.Models", "FeatureFlagsEnabledModel/XocBeatGamesFeaturesEnabledForViewerModel", feature = "Main+GraphQL+Models+FeatureFlagsEnabledModel+XocBeatGamesFeaturesEnabledForViewerModel")]
    class FeatureFlagsEnabledModel_XocBeatGamesFeaturesEnabledForViewerModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Feature_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Enabled_k__BackingField: crate::System::Nullable_1<bool>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Enabled() -> crate::System::Nullable_1<bool>;
            inst fn get_Feature() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Enabled(value: crate::System::Nullable_1<bool>);
            inst fn set_Feature(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
