use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Audio+G_AudioManager")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Audio", "G_AudioManager", feature = "Tayx+Graphy+Audio+G_AudioManager")]
    class G_AudioManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Tayx::Graphy::UI::IModifiableState,
            crate::Tayx::Graphy::UI::IMovable,
        }
        fields {
            pub m_audioGraphGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_audioDbText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_backgroundImages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_audioGraph: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioGraph>,
            pub m_audioMonitor: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioMonitor>,
            pub m_audioText: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioText>,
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
