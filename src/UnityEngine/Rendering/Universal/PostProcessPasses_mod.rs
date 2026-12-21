use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPasses")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPasses", feature = "UnityEngine+Rendering+Universal+PostProcessPasses")]
    struct PostProcessPasses {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ColorGradingLutPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass>,
            pub m_PostProcessPass: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPass>,
            pub m_FinalPostProcessPass: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPass>,
            pub m_AfterPostProcessColor: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ColorGradingLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_RendererPostProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub m_CurrentPostProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub m_BlitMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn Dispose();
            inst fn Recreate(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, ppParams: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessParams>);
            inst fn ReleaseRenderTargets();
            inst fn _ctor(rendererPostProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, postProcessParams: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessParams>) = ".ctor";
            inst fn get_afterPostProcessColor() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_colorGradingLut() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_colorGradingLutPass() -> __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass>;
            inst fn get_finalPostProcessPass() -> __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPass>;
            inst fn get_isCreated() -> bool;
            inst fn get_postProcessPass() -> __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPass>;
        }
    }
}
