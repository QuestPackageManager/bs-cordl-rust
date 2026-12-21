use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "PlatformNetworkPlayerModel", feature = "PlatformNetworkPlayerModel")]
    class PlatformNetworkPlayerModel: crate::GlobalNamespace::BaseNetworkPlayerModel {
        types {
            #[cfg(feature = "PlatformNetworkPlayerModel+CreatePartyConfig")]
            pub CreatePartyConfig = crate::GlobalNamespace::PlatformNetworkPlayerModel_CreatePartyConfig;
        }
        methods {
            virtual(63) fn DestroyPartyConnection();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_friends() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
        }
    }
}
#[cfg(feature = "cordl_class_PlatformNetworkPlayerModel+CreatePartyConfig")]
cordl_type! {
    #[il2cpp("", "PlatformNetworkPlayerModel/CreatePartyConfig", feature = "PlatformNetworkPlayerModel+CreatePartyConfig")]
    class PlatformNetworkPlayerModel_CreatePartyConfig: crate::GlobalNamespace::BaseNetworkPlayerModel_PartyConfig {
        implements {
            crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<__il::Gc<crate::GlobalNamespace::PlatformNetworkPlayerModel>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
