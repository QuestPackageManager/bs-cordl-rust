use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Ram+G_RamGraph")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Ram", "G_RamGraph", feature = "Tayx+Graphy+Ram+G_RamGraph")]
    class G_RamGraph: crate::Tayx::Graphy::Graph::G_Graph, marker = UnityObject {
        fields {
            pub m_imageAllocated: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_imageReserved: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_imageMono: __il::Gc<crate::UnityEngine::UI::Image>,
            pub ShaderFull: __il::Gc<crate::UnityEngine::Shader>,
            pub ShaderLight: __il::Gc<crate::UnityEngine::Shader>,
            pub m_isInitialized: bool,
            pub m_graphyManager: __il::Gc<crate::Tayx::Graphy::GraphyManager>,
            pub m_ramMonitor: __il::Gc<crate::Tayx::Graphy::Ram::G_RamMonitor>,
            pub m_resolution: i32,
            pub m_shaderGraphAllocated: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_shaderGraphReserved: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_shaderGraphMono: __il::Gc<crate::Tayx::Graphy::G_GraphShader>,
            pub m_allocatedArray: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_reservedArray: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_monoArray: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_highestMemory: f32,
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
