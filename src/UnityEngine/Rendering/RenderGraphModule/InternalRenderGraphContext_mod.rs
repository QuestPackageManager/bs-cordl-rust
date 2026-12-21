use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+InternalRenderGraphContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "InternalRenderGraphContext", feature = "UnityEngine+Rendering+RenderGraphModule+InternalRenderGraphContext")]
    class InternalRenderGraphContext: __il::Il2CppObject {
        fields {
            pub renderContext: crate::UnityEngine::Rendering::ScriptableRenderContext,
            pub cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub renderGraphPool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>,
            pub defaultResources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDefaultResources>,
            pub executingPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>,
            pub compilerContext: __il::Gc<__il::Il2CppObject>,
            pub contextlessTesting: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
