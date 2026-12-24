use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OverdrawRendererFeature")]
cordl_type! {
    #[il2cpp("", "OverdrawRendererFeature", feature = "OverdrawRendererFeature")]
    class OverdrawRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub _pass: __il::Gc<crate::GlobalNamespace::OverdrawComputePass>,
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            ctor fn New();
            static fn Register(recordOverdrawCompute: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, __il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32, i32>>);
            static fn Unregister(recordOverdrawCompute: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, __il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32, i32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
