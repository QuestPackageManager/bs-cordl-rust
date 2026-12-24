use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMissionNodesManager")]
cordl_type! {
    #[il2cpp("", "IMissionNodesManager", feature = "IMissionNodesManager")]
    interface IMissionNodesManager, contract = IMissionNodesManager_Methods {
        methods {
            virtual(1) fn get_allMissionNodes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::IMissionNode>>>;
            virtual(0) fn get_finalMissionNode() -> __il::Gc<crate::GlobalNamespace::IMissionNode>;
        }
    }
}
