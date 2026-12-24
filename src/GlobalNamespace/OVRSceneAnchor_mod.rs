use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneAnchor")]
cordl_type! {
    #[il2cpp("", "OVRSceneAnchor", feature = "OVRSceneAnchor")]
    class OVRSceneAnchor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _Space_k__BackingField: crate::GlobalNamespace::OVRSpace,
            pub _Uuid_k__BackingField: crate::System::Guid,
            pub _Anchor_k__BackingField: crate::GlobalNamespace::OVRAnchor,
            pub _IsTracked_k__BackingField: bool,
            pub _pose: crate::System::Nullable_1<crate::GlobalNamespace::OVRPlugin_Posef>,
            pub _isLocatable: bool,
            pub _supportedComponents: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>,
        }
        methods {
            inst fn ClearPoseCache();
            static fn GetSceneAnchors(anchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSceneAnchor>>>);
            static fn GetSceneAnchorsOfType<T>(anchors: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn Initialize(anchor: crate::GlobalNamespace::OVRAnchor);
            inst fn InitializeFrom(other: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>);
            inst fn IsComponentEnabled(spaceComponentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType) -> bool;
            inst fn IsComponentSupported(spaceComponentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn SyncComponent<T>(spaceComponentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType);
            inst fn TryUpdateTransform(useCache: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Anchor() -> crate::GlobalNamespace::OVRAnchor;
            inst fn get_IsTracked() -> bool;
            inst fn get_Space() -> crate::GlobalNamespace::OVRSpace;
            inst fn get_Uuid() -> crate::System::Guid;
            inst fn set_Anchor(value: crate::GlobalNamespace::OVRAnchor);
            inst fn set_IsTracked(value: bool);
            inst fn set_Space(value: crate::GlobalNamespace::OVRSpace);
            inst fn set_Uuid(value: crate::System::Guid);
        }
    }
}
