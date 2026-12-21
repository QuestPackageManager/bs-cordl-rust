use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+AutomaticColocationLauncher")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "AutomaticColocationLauncher", feature = "Meta+XR+MultiplayerBlocks+Colocation+AutomaticColocationLauncher")]
    class AutomaticColocationLauncher: __il::Il2CppObject {
        fields {
            pub ColocationReady: __il::Gc<crate::System::Action>,
            pub ColocationFailed: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ColocationFailedReason>>,
            pub _cameraRig: __il::Gc<crate::UnityEngine::GameObject>,
            pub _alignToAnchorTask: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub _myAlignmentAnchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>,
            pub _myPlayerId: u64,
            pub _myOculusId: u64,
            pub _networkData: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>,
            pub _networkMessenger: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>,
            pub _oculusIdToColocateTo: u64,
            pub _sharedAnchorManager: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::SharedAnchorManager>,
        }
        methods {
            inst fn AlignPlayerToAnchor();
            inst fn ColocateAutomatically();
            inst fn ColocateAutomaticallyInternal();
            inst fn ColocateByPlayerWithOculusId(oculusId: u64);
            inst fn ColocateByPlayerWithOculusIdInternal(oculusId: u64);
            inst fn CreateColocatedSpace();
            inst fn CreateColocatedSpaceInternal();
            inst fn CreateNewColocatedSpace();
            inst fn FindAlignmentAnchorUsedByOculusId(oculusId: u64) -> crate::System::Nullable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor>;
            inst fn GetAllAlignmentAnchors() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor>>;
            inst fn Init(networkData: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>, networkMessenger: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>, sharedAnchorManager: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::SharedAnchorManager>, cameraRig: __il::Gc<crate::UnityEngine::GameObject>, myPlayerId: u64, myOculusId: u64);
            inst fn LocalizeAnchor(anchorToLocalize: crate::System::Guid);
            ctor fn New();
            inst fn OnAnchorShareRequestCompleted(shareAndLocalizeParams: crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams);
            inst fn OnAnchorShareRequestReceived(shareAndLocalizeParams: crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams);
            inst fn SendAnchorShareRequest(anchor: crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor);
            inst fn ShareAndLocalizeAnchor(anchor: crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _ctor() = ".ctor";
            inst fn add_ColocationFailed(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ColocationFailedReason>>);
            inst fn add_ColocationReady(value: __il::Gc<crate::System::Action>);
            inst fn remove_ColocationFailed(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ColocationFailedReason>>);
            inst fn remove_ColocationReady(value: __il::Gc<crate::System::Action>);
        }
    }
}
