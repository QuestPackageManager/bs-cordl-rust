use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugUpdater", feature = "UnityEngine+Rendering+DebugUpdater")]
    class DebugUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Orientation: crate::UnityEngine::ScreenOrientation,
            pub m_RuntimeUiWasVisibleLastFrame: bool,
        }
        methods {
            inst fn AssignDefaultActions();
            inst fn CheckInputModuleExists();
            inst fn CreateDebugEventSystem();
            inst fn DestroyDebugEventSystem();
            static fn DisableRuntime();
            inst fn DoAfterInputModuleUpdated(action: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn EnableRuntime();
            inst fn EnsureExactlyOneEventSystem();
            static fn HandleInternalEventSystemComponents(uiEnabled: bool);
            ctor fn New();
            static fn RefreshRuntimeUINextFrame() -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn RuntimeInit();
            static fn SetEnabled(enabled: bool);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
