use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLClientProviderInstallerSO")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLClientProviderInstallerSO", feature = "BeatSaber+GraphQL+GraphQLClientProviderInstallerSO")]
    class GraphQLClientProviderInstallerSO: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _autoInitialize: bool,
            pub _endpoint: __il::Gc<__il::Il2CppString>,
            pub _isDevServer: bool,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn SetEndpoint(endpoint: __il::Gc<__il::Il2CppString>, isDevServer: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
