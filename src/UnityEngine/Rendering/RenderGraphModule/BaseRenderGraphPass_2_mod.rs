use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BaseRenderGraphPass`2", feature = "UnityEngine+Rendering+RenderGraphModule+BaseRenderGraphPass_2")]
    class BaseRenderGraphPass_2<PassData, TRenderGraphContext>: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass, contract = BaseRenderGraphPass_2_Methods {
        fields {
            pub data: PassData,
            pub renderFunc: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::BaseRenderFunc_2<PassData, TRenderGraphContext>>,
        }
        methods {
            virtual(7) fn GetRenderFuncHash() -> i32;
            virtual(6) fn HasRenderFunc() -> bool;
            inst fn Initialize(passIndex: i32, passData: PassData, passName: __il::Gc<__il::Il2CppString>, passType: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>);
            ctor fn New();
            virtual(5) fn Release(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>);
            inst fn _ctor() = ".ctor";
        }
    }
}
