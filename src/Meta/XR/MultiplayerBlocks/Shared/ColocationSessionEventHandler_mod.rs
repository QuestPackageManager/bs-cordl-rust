use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+ColocationSessionEventHandler")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "ColocationSessionEventHandler", feature = "Meta+XR+MultiplayerBlocks+Shared+ColocationSessionEventHandler")]
    class ColocationSessionEventHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub AnchorPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _colocationController: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::ColocationController>,
            pub _sharedAnchorManager: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::SharedAnchorManager>,
            pub _alignCameraToAnchor: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::AlignCameraToAnchor>,
            pub _cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnSessionCreated(groupUuid: crate::System::Guid);
            inst fn OnSessionDiscovered(groupUuid: crate::System::Guid);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
