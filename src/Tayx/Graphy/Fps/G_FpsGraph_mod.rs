use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Fps+G_FpsGraph")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Fps", "G_FpsGraph", feature = "Tayx+Graphy+Fps+G_FpsGraph")]
    class G_FpsGraph: crate::Tayx::Graphy::Graph::G_Graph, marker = UnityObject {
        fields {
            pub m_imageGraph: __il::Gc<crate::UnityEngine::UI::Image>,
            pub ShaderFull: __il::Gc<crate::UnityEngine::Shader>,
            pub ShaderLight: __il::Gc<crate::UnityEngine::Shader>,
            pub m_isInitialized: bool,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_fpsMonitor: __il::Gc<crate::Tayx::Graphy::Fps::G_FpsMonitor>,
            pub m_resolution: i32,
            pub m_shaderGraph: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_fpsArray: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_highestFps: i32,
        }
        methods {
            virtual(5) fn CreatePoints();
            inst fn Init();
            ctor fn New();
            inst fn Update();
            virtual(4) fn UpdateGraph();
            inst fn UpdateParameters();
            inst fn _ctor() = ".ctor";
        }
    }
}
