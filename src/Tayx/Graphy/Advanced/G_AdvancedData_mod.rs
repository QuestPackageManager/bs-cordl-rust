use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Advanced+G_AdvancedData")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Advanced", "G_AdvancedData", feature = "Tayx+Graphy+Advanced+G_AdvancedData")]
    class G_AdvancedData: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::Tayx::Graphy::UI::IModifiableState,
            crate::Tayx::Graphy::UI::IMovable,
        }
        fields {
            pub m_backgroundImages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub m_graphicsDeviceVersionText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_processorTypeText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_operatingSystemText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_systemMemoryText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_graphicsDeviceNameText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_graphicsMemorySizeText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_screenResolutionText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_gameWindowResolutionText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_updateRate: f32,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_deltaTime: f32,
            pub m_sb: __il::Gc<crate::System::Text::StringBuilder>,
            pub m_previousModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_currentModuleState: crate::Tayx::Graphy::GraphyManager_ModuleState,
            pub m_windowStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn OnEnable();
            inst fn RefreshParameters();
            inst fn RestorePreviousState();
            inst fn SetPosition(newModulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition);
            inst fn SetState(state: crate::Tayx::Graphy::GraphyManager_ModuleState, silentUpdate: bool);
            inst fn Update();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
