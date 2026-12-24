use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Graphic")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Graphic", feature = "UnityEngine+UI+Graphic")]
    class Graphic: crate::UnityEngine::EventSystems::UIBehaviour, contract = Graphic_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_Color: crate::UnityEngine::Color,
            pub m_SkipLayoutUpdate: bool,
            pub m_SkipMaterialUpdate: bool,
            pub m_RaycastTarget: bool,
            pub m_RaycastTargetCache: bool,
            pub m_RaycastPadding: crate::UnityEngine::Vector4,
            pub m_RectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CanvasRenderer: __il::Gc<crate::UnityEngine::CanvasRenderer>,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_VertsDirty: bool,
            pub m_MaterialDirty: bool,
            pub m_OnDirtyLayoutCallback: __il::Gc<crate::UnityEngine::Events::UnityAction>,
            pub m_OnDirtyVertsCallback: __il::Gc<crate::UnityEngine::Events::UnityAction>,
            pub m_OnDirtyMaterialCallback: __il::Gc<crate::UnityEngine::Events::UnityAction>,
            pub m_CachedMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_CachedUvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub m_ColorTweenRunner: __il::Gc<crate::UnityEngine::UI::CoroutineTween::TweenRunner_1<crate::UnityEngine::UI::CoroutineTween::ColorTween>>,
            pub _useLegacyMeshGeneration_k__BackingField: bool,
        }
        methods {
            inst fn CacheCanvas();
            static fn CreateColorFromAlpha(alpha: f32) -> crate::UnityEngine::Color;
            virtual(49) fn CrossFadeAlpha(alpha: f32, duration: f32, ignoreTimeScale: bool);
            virtual(47) fn CrossFadeColor_Color_f32__cordl_bool__cordl_bool0(targetColor: crate::UnityEngine::Color, duration: f32, ignoreTimeScale: bool, useAlpha: bool) = "CrossFadeColor";
            virtual(48) fn CrossFadeColor__cordl_bool1(targetColor: crate::UnityEngine::Color, duration: f32, ignoreTimeScale: bool, useAlpha: bool, useRGB: bool) = "CrossFadeColor";
            inst fn DoLegacyMeshGeneration();
            inst fn DoMeshGeneration();
            inst fn GetPixelAdjustedRect() -> crate::UnityEngine::Rect;
            virtual(39) fn GraphicUpdateComplete();
            virtual(38) fn LayoutComplete();
            ctor fn New();
            virtual(11) fn OnBeforeTransformParentChanged();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(36) fn OnCullingChanged();
            virtual(8) fn OnDestroy();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(42) fn OnFillVBO(vbo: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
            virtual(43) fn OnPopulateMesh_Mesh0(m: __il::Gc<crate::UnityEngine::Mesh>) = "OnPopulateMesh";
            virtual(44) fn OnPopulateMesh_VertexHelper1(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>) = "OnPopulateMesh";
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(12) fn OnTransformParentChanged();
            inst fn PixelAdjustPoint(point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            virtual(46) fn Raycast_Vector2_Camera0(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool = "Raycast";
            inst fn Raycast__cordl_bool1(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>, ignoreMasks: bool) -> bool = "Raycast";
            virtual(37) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            inst fn RegisterDirtyLayoutCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn RegisterDirtyMaterialCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn RegisterDirtyVerticesCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            virtual(26) fn SetAllDirty();
            virtual(27) fn SetLayoutDirty();
            virtual(29) fn SetMaterialDirty();
            virtual(45) fn SetNativeSize();
            inst fn SetRaycastDirty();
            virtual(28) fn SetVerticesDirty();
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UnregisterDirtyLayoutCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn UnregisterDirtyMaterialCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn UnregisterDirtyVerticesCallback(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            virtual(41) fn UpdateGeometry();
            virtual(40) fn UpdateMaterial();
            inst fn _ctor() = ".ctor";
            inst fn get_canvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            inst fn get_canvasRenderer() -> __il::Gc<crate::UnityEngine::CanvasRenderer>;
            virtual(22) fn get_color() -> crate::UnityEngine::Color;
            static fn get_defaultGraphicMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(31) fn get_defaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_depth() -> i32;
            virtual(35) fn get_mainTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            virtual(32) fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(34) fn get_materialForRendering() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_raycastPadding() -> crate::UnityEngine::Vector4;
            virtual(24) fn get_raycastTarget() -> bool;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_useLegacyMeshGeneration() -> bool;
            static fn get_workerMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            virtual(23) fn set_color(value: crate::UnityEngine::Color);
            virtual(33) fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_raycastPadding(value: crate::UnityEngine::Vector4);
            virtual(25) fn set_raycastTarget(value: bool);
            inst fn set_useLegacyMeshGeneration(value: bool);
        }
    }
}
