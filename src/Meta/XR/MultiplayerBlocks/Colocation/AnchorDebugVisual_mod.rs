use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+AnchorDebugVisual")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "AnchorDebugVisual", feature = "Meta+XR+MultiplayerBlocks+Colocation+AnchorDebugVisual")]
    class AnchorDebugVisual: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDebugVisibilityChanged();
            inst fn _ctor() = ".ctor";
            static fn add__debugVisibilityChanged(value: __il::Gc<crate::System::Action>);
            static fn get_DebugVisualsVisible() -> bool;
            static fn remove__debugVisibilityChanged(value: __il::Gc<crate::System::Action>);
            static fn set_DebugVisualsVisible(value: bool);
        }
    }
}
