use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Fps+G_FpsText")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Fps", "G_FpsText", feature = "Tayx+Graphy+Fps+G_FpsText")]
    class G_FpsText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_fpsText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_msText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_msTextGPU: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_avgFpsText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_onePercentFpsText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_zero1PercentFpsText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_fpsMonitor: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsMonitor>,
            pub m_updateRate: i32,
            pub m_frameCount: i32,
            pub m_deltaTime: f32,
            pub m_fps: f32,
            pub m_cpuMs: f32,
            pub m_gpuMs: f32,
        }
        consts {
            m_msStringFormat: &'static str = "0.0";
        }
        methods {
            inst fn Awake();
            inst fn Init();
            ctor fn New();
            inst fn SetFpsRelatedTextColor(text: __il::Gc<crate::UnityEngine::UI::Text>, fps: f32);
            inst fn SetFrameTimeRelatedTextColor(text: __il::Gc<crate::UnityEngine::UI::Text>, frameTime: f32);
            inst fn Update();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
