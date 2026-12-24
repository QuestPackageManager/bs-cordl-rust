use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Fps+G_FpsManager")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Fps", "G_FpsManager", feature = "Tayx+Graphy+Fps+G_FpsManager")]
    class G_FpsManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Tayx::Graphy::UI::IModifiableState,
            crate::Tayx::Graphy::UI::IMovable,
        }
        fields {
            pub m_fpsGraphGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_nonBasicTextGameObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub m_backgroundImages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_fpsGraph: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsGraph>,
            pub m_fpsMonitor: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsMonitor>,
            pub m_fpsText: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsText>,
            pub m_rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_childrenGameObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub m_previousModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_currentModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
        }
        methods {
            inst fn Awake();
            inst fn Init();
            ctor fn New();
            inst fn RefreshParameters();
            inst fn RestorePreviousState();
            inst fn SetGraphActive(active: bool);
            inst fn SetPosition(newModulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition);
            inst fn SetState(state: crate::Tayx::Graphy::GraphyManager_ModuleState, silentUpdate: bool);
            inst fn Start();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
