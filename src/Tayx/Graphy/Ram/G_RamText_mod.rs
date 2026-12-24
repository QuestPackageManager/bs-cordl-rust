use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Ram+G_RamText")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Ram", "G_RamText", feature = "Tayx+Graphy+Ram+G_RamText")]
    class G_RamText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_allocatedSystemMemorySizeText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_reservedSystemMemorySizeText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_monoSystemMemorySizeText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_ramMonitor: __il::Gc<crate::Tayx::Graphy::Ram::G_RamMonitor>,
            pub m_updateRate: f32,
            pub m_deltaTime: f32,
        }
        methods {
            inst fn Awake();
            inst fn Init();
            ctor fn New();
            inst fn Update();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
