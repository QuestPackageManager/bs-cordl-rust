use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SelectionPickerRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPickerRenderer", feature = "UnityEngine+ProBuilder+SelectionPickerRenderer")]
    class SelectionPickerRenderer: __il::Il2CppObject {
        consts {
            k_FacePickerOcclusionTintUniform: &'static str = "_Tint";
            k_MinEdgePixelsForValidSelection: u32 = 1u32;
            k_PickerHashMax: u32 = 16777215u32;
            k_PickerHashMin: u32 = 1u32;
            k_PickerHashNone: u32 = 0u32;
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+ISelectionPickerRenderer")]
            ISelectionPickerRenderer = crate::UnityEngine::ProBuilder::SelectionPickerRenderer_ISelectionPickerRenderer;
            #[cfg(feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererHDRP")]
            pub SelectionPickerRendererHDRP = crate::UnityEngine::ProBuilder::SelectionPickerRenderer_SelectionPickerRendererHDRP;
            #[cfg(feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererStandard")]
            pub SelectionPickerRendererStandard = crate::UnityEngine::ProBuilder::SelectionPickerRenderer_SelectionPickerRendererStandard;
            #[cfg(feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererURP")]
            pub SelectionPickerRendererURP = crate::UnityEngine::ProBuilder::SelectionPickerRenderer_SelectionPickerRendererURP;
        }
        methods {
            static fn BuildEdgeMesh(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, map: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, crate::UnityEngine::ProBuilder::Edge>>>, index: __il::ByRefMut<u32>) -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn BuildVertexMesh(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, map: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, i32>>>, index: __il::ByRefMut<u32>) -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn DecodeRGBA(color: crate::UnityEngine::Color32) -> u32;
            static fn EncodeRGBA(hash: u32) -> crate::UnityEngine::Color32;
            static fn GenerateEdgePickingObjects(selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, crate::UnityEngine::ProBuilder::Edge>>>>, depthObjects: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>>, pickerObjects: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>>);
            static fn GenerateFacePickingObjects(selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::UnityEngine::ProBuilder::Face>>>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn GenerateVertexPickingObjects(selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, i32>>>>, depthObjects: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>>, pickerObjects: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>>);
            static fn PickEdgesInRect(camera: __il::Gc<crate::UnityEngine::Camera>, pickerRect: crate::UnityEngine::Rect, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, renderTextureWidth: i32, renderTextureHeight: i32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::ProBuilder::Edge>>>>;
            static fn PickFacesInRect(camera: __il::Gc<crate::UnityEngine::Camera>, pickerRect: crate::UnityEngine::Rect, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, renderTextureWidth: i32, renderTextureHeight: i32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>>>;
            static fn PickVerticesInRect(camera: __il::Gc<crate::UnityEngine::Camera>, pickerRect: crate::UnityEngine::Rect, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, renderTextureWidth: i32, renderTextureHeight: i32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>>>;
            static fn RenderSelectionPickerTexture_ByRefMut_i32_0(camera: __il::Gc<crate::UnityEngine::Camera>, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::UnityEngine::ProBuilder::Face>>>>>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D> = "RenderSelectionPickerTexture";
            static fn RenderSelectionPickerTexture__cordl_bool_ByRefMut_i32_1(camera: __il::Gc<crate::UnityEngine::Camera>, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, i32>>>>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D> = "RenderSelectionPickerTexture";
            static fn RenderSelectionPickerTexture__cordl_bool_ByRefMut_i32_2(camera: __il::Gc<crate::UnityEngine::Camera>, selection: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, doDepthTest: bool, map: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, crate::UnityEngine::ProBuilder::Edge>>>>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D> = "RenderSelectionPickerTexture";
            static fn ShouldUseHDRP() -> bool;
            static fn ShouldUseURP() -> bool;
            static fn get_pickerRenderer() -> __il::Gc<crate::UnityEngine::ProBuilder::SelectionPickerRenderer_ISelectionPickerRenderer>;
            static fn get_renderTextureFormat() -> crate::UnityEngine::RenderTextureFormat;
            static fn get_textureFormat() -> crate::UnityEngine::TextureFormat;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ProBuilder+SelectionPickerRenderer+ISelectionPickerRenderer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPickerRenderer/ISelectionPickerRenderer", feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+ISelectionPickerRenderer")]
    interface SelectionPickerRenderer_ISelectionPickerRenderer, contract = SelectionPickerRenderer_ISelectionPickerRenderer_Methods {
        methods {
            virtual(0) fn RenderLookupTexture(camera: __il::Gc<crate::UnityEngine::Camera>, shader: __il::Gc<crate::UnityEngine::Shader>, tag: __il::Gc<__il::Il2CppString>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererHDRP"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPickerRenderer/SelectionPickerRendererHDRP", feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererHDRP")]
    class SelectionPickerRenderer_SelectionPickerRendererHDRP: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::SelectionPickerRenderer_ISelectionPickerRenderer,
        }
        methods {
            ctor fn New();
            inst fn RenderLookupTexture(camera: __il::Gc<crate::UnityEngine::Camera>, shader: __il::Gc<crate::UnityEngine::Shader>, tag: __il::Gc<__il::Il2CppString>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererStandard"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPickerRenderer/SelectionPickerRendererStandard", feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererStandard")]
    class SelectionPickerRenderer_SelectionPickerRendererStandard: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::SelectionPickerRenderer_ISelectionPickerRenderer,
        }
        methods {
            ctor fn New();
            inst fn RenderLookupTexture(camera: __il::Gc<crate::UnityEngine::Camera>, shader: __il::Gc<crate::UnityEngine::Shader>, tag: __il::Gc<__il::Il2CppString>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererURP"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPickerRenderer/SelectionPickerRendererURP", feature = "UnityEngine+ProBuilder+SelectionPickerRenderer+SelectionPickerRendererURP")]
    class SelectionPickerRenderer_SelectionPickerRendererURP: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ProBuilder::SelectionPickerRenderer_ISelectionPickerRenderer,
        }
        methods {
            static fn CustomRenderPass(ctx: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            ctor fn New();
            inst fn RenderLookupTexture(camera: __il::Gc<crate::UnityEngine::Camera>, shader: __il::Gc<crate::UnityEngine::Shader>, tag: __il::Gc<__il::Il2CppString>, width: i32, height: i32) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn _ctor() = ".ctor";
        }
    }
}
