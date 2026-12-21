use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "OculusNetworkPlayerModel", feature = "OculusNetworkPlayerModel")]
    class OculusNetworkPlayerModel: crate::GlobalNamespace::PlatformNetworkPlayerModel {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
