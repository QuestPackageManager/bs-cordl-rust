use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextMeshPro")]
cordl_type! {
    #[il2cpp("TMPro", "TextMeshPro", feature = "TMPro+TextMeshPro")]
    class TextMeshPro: crate::TMPro::TMP_Text, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub _SortingLayer: i32,
            pub _SortingLayerID: i32,
            pub _SortingOrder: i32,
            pub OnPreRenderText: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>,
            pub m_hasFontAssetChanged: bool,
            pub m_previousLossyScaleY: f32,
            pub m_renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub m_meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub m_isFirstAllocation: bool,
            pub m_max_characters: i32,
            pub m_max_numberOfLines: i32,
            pub m_subTextObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TMP_SubMesh>>>,
            pub m_maskType: crate::TMPro::MaskingTypes,
            pub m_EnvMapMatrix: crate::UnityEngine::Matrix4x4,
            pub m_RectTransformCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_isRegisteredForEvents: bool,
            pub materialIndexPairs: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn CalculateLayoutInputHorizontal();
            inst fn CalculateLayoutInputVertical();
            virtual(130) fn ClearMesh(updateMesh: bool);
            virtual(119) fn ComputeMarginSize();
            inst fn CreateMaterialInstance();
            virtual(128) fn DestroySubMeshObjects();
            inst fn DisableMasking();
            inst fn EnableMasking();
            virtual(106) fn ForceMeshUpdate(ignoreActiveState: bool, forceTextReparsing: bool);
            virtual(142) fn GenerateTextMesh();
            virtual(116) fn GetCompoundBounds() -> crate::UnityEngine::Bounds;
            virtual(91) fn GetMaterial(mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(95) fn GetMaterials(mats: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(93) fn GetSharedMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(105) fn GetTextContainerLocalCorners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            virtual(118) fn GetTextInfo(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::TMPro::TMP_TextInfo>;
            virtual(132) fn InternalUpdate();
            virtual(89) fn LoadFontAsset();
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn OnPreRenderObject();
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(12) fn OnTransformParentChanged();
            virtual(37) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            virtual(127) fn SetActiveSubMeshes(state: bool);
            inst fn SetActiveSubTextObjectRenderers(state: bool);
            virtual(26) fn SetAllDirty();
            virtual(114) fn SetArraySizes(textProcessingArray: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>) -> i32;
            virtual(101) fn SetCulling();
            virtual(97) fn SetFaceColor(color: crate::UnityEngine::Color32);
            virtual(27) fn SetLayoutDirty();
            inst fn SetMaskCoordinates_Vector4_0(coords: crate::UnityEngine::Vector4) = "SetMaskCoordinates";
            inst fn SetMaskCoordinates_f32_f32_1(coords: crate::UnityEngine::Vector4, softX: f32, softY: f32) = "SetMaskCoordinates";
            inst fn SetMask_MaskingTypes2(maskType: crate::TMPro::MaskingTypes) = "SetMask";
            inst fn SetMask_Vector4_0(_cordl_type: crate::TMPro::MaskingTypes, maskCoords: crate::UnityEngine::Vector4) = "SetMask";
            inst fn SetMask_Vector4_f32_f32_1(_cordl_type: crate::TMPro::MaskingTypes, maskCoords: crate::UnityEngine::Vector4, softnessX: f32, softnessY: f32) = "SetMask";
            virtual(29) fn SetMaterialDirty();
            inst fn SetMeshFilters(state: bool);
            virtual(98) fn SetOutlineColor(color: crate::UnityEngine::Color32);
            virtual(99) fn SetOutlineThickness(thickness: f32);
            inst fn SetPerspectiveCorrection();
            virtual(100) fn SetShaderDepth();
            virtual(90) fn SetSharedMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            virtual(94) fn SetSharedMaterials(materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            virtual(28) fn SetVerticesDirty();
            inst fn UpdateEnvMapMatrix();
            inst fn UpdateFontAsset();
            virtual(107) fn UpdateGeometry(mesh: __il::Gc<crate::UnityEngine::Mesh>, index: i32);
            inst fn UpdateMask();
            virtual(40) fn UpdateMaterial();
            virtual(111) fn UpdateMeshPadding();
            inst fn UpdateSDFScale(scaleDelta: f32);
            inst fn UpdateSubMeshSortingLayerID(id: i32);
            inst fn UpdateSubMeshSortingOrder(order: i32);
            virtual(109) fn UpdateVertexData_1() = "UpdateVertexData";
            virtual(108) fn UpdateVertexData_TMP_VertexDataUpdateFlags0(flags: crate::TMPro::TMP_VertexDataUpdateFlags) = "UpdateVertexData";
            inst fn ValidateEnvMapProperty();
            inst fn _ctor() = ".ctor";
            virtual(78) fn add_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            virtual(75) fn get_autoSizeTextContainer() -> bool;
            inst fn get_maskType() -> crate::TMPro::MaskingTypes;
            virtual(77) fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_meshFilter() -> __il::Gc<crate::UnityEngine::MeshFilter>;
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
            inst fn get_sortingLayerID() -> i32;
            inst fn get_sortingOrder() -> i32;
            inst fn get_textContainer() -> __il::Gc<crate::TMPro::TextContainer>;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(79) fn remove_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            virtual(76) fn set_autoSizeTextContainer(value: bool);
            inst fn set_maskType(value: crate::TMPro::MaskingTypes);
            inst fn set_sortingLayerID(value: i32);
            inst fn set_sortingOrder(value: i32);
        }
    }
}
