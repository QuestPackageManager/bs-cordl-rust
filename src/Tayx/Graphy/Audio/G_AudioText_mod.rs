use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Audio+G_AudioText")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Audio", "G_AudioText", feature = "Tayx+Graphy+Audio+G_AudioText")]
    class G_AudioText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_DBText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_audioMonitor: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioMonitor>,
            pub m_updateRate: i32,
            pub m_deltaTimeOffset: f32,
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
