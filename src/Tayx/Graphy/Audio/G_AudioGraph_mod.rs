use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Audio+G_AudioGraph")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Audio", "G_AudioGraph", feature = "Tayx+Graphy+Audio+G_AudioGraph")]
    class G_AudioGraph: crate::Tayx::Graphy::Graph::G_Graph, marker = UnityObject {
        fields {
            pub m_imageGraph: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_imageGraphHighestValues: __il::Gc<crate::UnityEngine::UI::Image>,
            pub ShaderFull: __il::Gc<crate::UnityEngine::Shader>,
            pub ShaderLight: __il::Gc<crate::UnityEngine::Shader>,
            pub m_isInitialized: bool,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_audioMonitor: __il::Gc<crate::Tayx::Graphy::Audio::G_AudioMonitor>,
            pub m_resolution: i32,
            pub m_shaderGraph: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_shaderGraphHighestValues: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_graphArray: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_graphArrayHighestValue: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            virtual(5) fn CreatePoints();
            inst fn Init();
            ctor fn New();
            inst fn OnEnable();
            inst fn Update();
            virtual(4) fn UpdateGraph();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
