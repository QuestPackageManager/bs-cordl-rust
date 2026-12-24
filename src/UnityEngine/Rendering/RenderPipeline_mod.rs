use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipeline", feature = "UnityEngine+Rendering+RenderPipeline")]
    class RenderPipeline: __il::Il2CppObject, contract = RenderPipeline_Methods {
        fields {
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderPipeline+StandardRequest")]
            pub StandardRequest = crate::UnityEngine::Rendering::RenderPipeline_StandardRequest;
        }
        methods {
            static fn BeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn BeginContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn Dispose_0() = "Dispose";
            virtual(8) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn EndCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn EndContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn InternalProcessRenderRequests<RequestData>(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>, renderRequest: RequestData);
            inst fn InternalRender(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            virtual(6) fn IsRenderRequestSupported<RequestData>(camera: __il::Gc<crate::UnityEngine::Camera>, data: RequestData) -> bool;
            ctor fn New();
            virtual(5) fn ProcessRenderRequests<RequestData>(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>, renderRequest: RequestData);
            virtual(4) fn Render_Il2CppArray0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>) = "Render";
            virtual(7) fn Render_List_1_1(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>) = "Render";
            static fn SubmitRenderRequest<RequestData>(camera: __il::Gc<crate::UnityEngine::Camera>, data: RequestData);
            static fn SupportsRenderRequest<RequestData>(camera: __il::Gc<crate::UnityEngine::Camera>, data: RequestData) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_defaultSettings() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGlobalSettings>;
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipeline+StandardRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipeline/StandardRequest", feature = "UnityEngine+Rendering+RenderPipeline+StandardRequest")]
    class RenderPipeline_StandardRequest: __il::Il2CppObject {
        fields {
            pub destination: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub mipLevel: i32,
            pub face: crate::UnityEngine::CubemapFace,
            pub slice: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
