use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLClientProviderInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLClientProviderInstaller", feature = "BeatSaber+GraphQL+GraphQLClientProviderInstaller")]
    class GraphQLClientProviderInstaller: crate::Zenject::Installer_2<__il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings>, __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstaller>> {
        fields {
            pub _graphQlClientProviderSettings: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings>,
        }
        methods {
            virtual(7) fn InstallBindings();
            ctor fn New(graphQlClientProviderSettings: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings>);
            inst fn _ctor(graphQlClientProviderSettings: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings>) = ".ctor";
        }
    }
}
