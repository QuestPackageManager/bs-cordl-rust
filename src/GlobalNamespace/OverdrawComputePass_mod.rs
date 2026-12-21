use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OverdrawComputePass")]
cordl_type! {
    #[il2cpp("", "OverdrawComputePass", feature = "OverdrawComputePass")]
    class OverdrawComputePass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _recordOverdrawCompute: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, __il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32, i32>>,
        }
        types {
            #[cfg(feature = "OverdrawComputePass+PassData")]
            pub PassData = crate::GlobalNamespace::OverdrawComputePass_PassData;
        }
        methods {
            static fn Execute(data: __il::Gc<crate::GlobalNamespace::OverdrawComputePass_PassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            ctor fn New();
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn Setup(recordOverdrawCompute: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, __il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32, i32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OverdrawComputePass+PassData")]
cordl_type! {
    #[il2cpp("", "OverdrawComputePass/PassData", feature = "OverdrawComputePass+PassData")]
    class OverdrawComputePass_PassData: __il::Il2CppObject {
        fields {
            pub colorTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub width: i32,
            pub height: i32,
            pub recordOverdrawCompute: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, __il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32, i32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
