use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JumpMarker")]
cordl_type! {
    #[il2cpp("", "JumpMarker", feature = "JumpMarker")]
    class JumpMarker: crate::UnityEngine::Timeline::Marker, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotification,
        }
        fields {
            pub _destination: __il::Gc<crate::GlobalNamespace::JumpDestinationMarker>,
            pub _id_k__BackingField: crate::UnityEngine::PropertyName,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> crate::UnityEngine::PropertyName;
            inst fn get_jumpDestination() -> __il::Gc<crate::GlobalNamespace::JumpDestinationMarker>;
        }
    }
}
