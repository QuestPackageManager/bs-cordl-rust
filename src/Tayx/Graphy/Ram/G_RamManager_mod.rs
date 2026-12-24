use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Ram+G_RamManager")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Ram", "G_RamManager", feature = "Tayx+Graphy+Ram+G_RamManager")]
    class G_RamManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Tayx::Graphy::UI::IModifiableState,
            crate::Tayx::Graphy::UI::IMovable,
        }
        fields {
            pub m_ramGraphGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_backgroundImages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_ramGraph: __il::Gc<crate::Tayx::Graphy::Ram::G_RamGraph>,
            pub m_ramText: __il::Gc<crate::Tayx::Graphy::Ram::G_RamText>,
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
