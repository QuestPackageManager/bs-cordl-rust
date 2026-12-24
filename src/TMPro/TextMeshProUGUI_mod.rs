use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextMeshProUGUI")]
cordl_type! {
    #[il2cpp("TMPro", "TextMeshProUGUI", feature = "TMPro+TextMeshProUGUI")]
    class TextMeshProUGUI: crate::TMPro::TMP_Text, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub m_isRebuildingLayout: bool,
            pub m_DelayedGraphicRebuild: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_DelayedMaterialRebuild: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_ShouldUpdateCulling: bool,
            pub m_ClipRect: crate::UnityEngine::Rect,
            pub m_ValidRect: bool,
            pub OnPreRenderText: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>,
            pub m_hasFontAssetChanged: bool,
            pub m_subTextObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TMP_SubMeshUI>>>,
            pub m_previousLossyScaleY: f32,
            pub m_RectTransformCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_canvasRenderer: __il::Gc<crate::UnityEngine::CanvasRenderer>,
            pub m_canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_CanvasScaleFactor: f32,
            pub m_isFirstAllocation: bool,
            pub m_max_characters: i32,
            pub m_baseMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_isScrollRegionSet: bool,
            pub m_maskOffset: crate::UnityEngine::Vector4,
            pub m_EnvMapMatrix: crate::UnityEngine::Matrix4x4,
            pub m_isRegisteredForEvents: bool,
            pub materialIndexPairs: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn CalculateLayoutInputHorizontal();
            inst fn CalculateLayoutInputVertical();
            virtual(129) fn ClearMesh();
            virtual(119) fn ComputeMarginSize();
            virtual(59) fn Cull(clipRect: crate::UnityEngine::Rect, validRect: bool);
            inst fn DelayedGraphicRebuild() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn DelayedMaterialRebuild() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(128) fn DestroySubMeshObjects();
            inst fn DisableMasking();
            inst fn EnableMasking();
            virtual(106) fn ForceMeshUpdate(ignoreActiveState: bool, forceTextReparsing: bool);
            virtual(142) fn GenerateTextMesh();
            inst fn GetCanvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            virtual(117) fn GetCanvasSpaceClippingRect() -> crate::UnityEngine::Rect;
            virtual(116) fn GetCompoundBounds() -> crate::UnityEngine::Bounds;
            virtual(91) fn GetMaterial(mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(95) fn GetMaterials(mats: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(58) fn GetModifiedMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(93) fn GetSharedMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(105) fn GetTextContainerLocalCorners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            virtual(118) fn GetTextInfo(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::TMPro::TMP_TextInfo>;
            virtual(113) fn InternalCrossFadeAlpha(alpha: f32, duration: f32, ignoreTimeScale: bool);
            virtual(112) fn InternalCrossFadeColor(targetColor: crate::UnityEngine::Color, duration: f32, ignoreTimeScale: bool, useAlpha: bool);
            virtual(132) fn InternalUpdate();
            virtual(89) fn LoadFontAsset();
            ctor fn New();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(8) fn OnDestroy();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn OnPreRenderCanvas();
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(12) fn OnTransformParentChanged();
            virtual(37) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            virtual(63) fn RecalculateClipping();
            virtual(127) fn SetActiveSubMeshes(state: bool);
            virtual(26) fn SetAllDirty();
            virtual(114) fn SetArraySizes(textProcessingArray: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>) -> i32;
            virtual(101) fn SetCulling();
            virtual(97) fn SetFaceColor(color: crate::UnityEngine::Color32);
            virtual(27) fn SetLayoutDirty();
            virtual(29) fn SetMaterialDirty();
            inst fn SetMeshArrays(_cordl_size: i32);
            virtual(98) fn SetOutlineColor(color: crate::UnityEngine::Color32);
            virtual(99) fn SetOutlineThickness(thickness: f32);
            inst fn SetPerspectiveCorrection();
            virtual(100) fn SetShaderDepth();
            virtual(90) fn SetSharedMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            virtual(94) fn SetSharedMaterials(materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            virtual(28) fn SetVerticesDirty();
            virtual(102) fn UpdateCulling();
            inst fn UpdateEnvMapMatrix();
            inst fn UpdateFontAsset();
            virtual(107) fn UpdateGeometry(mesh: __il::Gc<crate::UnityEngine::Mesh>, index: i32);
            inst fn UpdateMask();
            virtual(40) fn UpdateMaterial();
            virtual(111) fn UpdateMeshPadding();
            inst fn UpdateSDFScale(scaleDelta: f32);
            inst fn UpdateSubObjectPivot();
            virtual(109) fn UpdateVertexData_1() = "UpdateVertexData";
            virtual(108) fn UpdateVertexData_TMP_VertexDataUpdateFlags0(flags: crate::TMPro::TMP_VertexDataUpdateFlags) = "UpdateVertexData";
            inst fn ValidateEnvMapProperty();
            inst fn _ctor() = ".ctor";
            virtual(78) fn add_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            virtual(75) fn get_autoSizeTextContainer() -> bool;
            inst fn get_canvasRenderer() -> __il::Gc<crate::UnityEngine::CanvasRenderer>;
            inst fn get_maskOffset() -> crate::UnityEngine::Vector4;
            virtual(34) fn get_materialForRendering() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(77) fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            virtual(79) fn remove_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            virtual(76) fn set_autoSizeTextContainer(value: bool);
            inst fn set_maskOffset(value: crate::UnityEngine::Vector4);
        }
    }
}
