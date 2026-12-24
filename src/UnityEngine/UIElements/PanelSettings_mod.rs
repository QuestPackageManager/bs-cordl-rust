use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelSettings", feature = "UnityEngine+UIElements+PanelSettings")]
    class PanelSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub themeUss: __il::Gc<crate::UnityEngine::UIElements::ThemeStyleSheet>,
            pub m_DisableNoThemeWarning: bool,
            pub m_TargetTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_RenderMode: crate::UnityEngine::UIElements::PanelRenderMode,
            pub m_ColliderUpdateMode: crate::UnityEngine::UIElements::ColliderUpdateMode,
            pub m_ColliderIsTrigger: bool,
            pub m_ScaleMode: crate::UnityEngine::UIElements::PanelScaleMode,
            pub m_ReferenceSpritePixelsPerUnit: f32,
            pub m_PixelsPerUnit: f32,
            pub m_Scale: f32,
            pub m_ReferenceDpi: f32,
            pub m_FallbackDpi: f32,
            pub m_ReferenceResolution: crate::UnityEngine::Vector2Int,
            pub m_ScreenMatchMode: crate::UnityEngine::UIElements::PanelScreenMatchMode,
            pub m_Match: f32,
            pub m_SortingOrder: f32,
            pub m_TargetDisplay: i32,
            pub m_BindingLogLevel: crate::UnityEngine::UIElements::BindingLogLevel,
            pub m_ClearDepthStencil: bool,
            pub m_ClearColor: bool,
            pub m_ColorClearValue: crate::UnityEngine::Color,
            pub m_VertexBudget: u32,
            pub m_TextureSlotCount: crate::UnityEngine::UIElements::TextureSlotCount,
            pub m_PanelAccess: __il::Gc<crate::UnityEngine::UIElements::PanelSettings_RuntimePanelAccess>,
            pub m_AttachedUIDocumentsList: __il::Gc<crate::UnityEngine::UIElements::UIDocumentList>,
            pub m_DynamicAtlasSettings: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasSettings>,
            pub m_AtlasBlitShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_DefaultShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_RuntimeGaussianBlurShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_RuntimeColorEffectShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_SDFShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_BitmapShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_SpriteShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_ICUDataAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub forceGammaRendering: bool,
            pub textSettings: __il::Gc<crate::UnityEngine::UIElements::PanelTextSettings>,
            pub m_TargetRect: crate::UnityEngine::Rect,
            pub m_ResolvedScale: f32,
            pub m_OldThemeUss: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub _ScreenDPI_k__BackingField: f32,
            pub m_PanelChangeReceiver: __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>,
            pub m_AssignedScreenToPanel: __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector3>>,
        }
        consts {
            DefaultDpi: f32 = 96f32;
            k_DefaultScaleValue: f32 = 1f32;
            k_DefaultSortingOrder: i32 = 0i32;
            k_DefaultStyleSheetPath: &'static str = "Packages/com.unity.ui/PackageResources/StyleSheets/Generated/Default.tss.asset";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PanelSettings+RuntimePanelAccess")]
            pub RuntimePanelAccess = crate::UnityEngine::UIElements::PanelSettings_RuntimePanelAccess;
        }
        methods {
            inst fn ApplyPanelSettings();
            inst fn ApplySortingOrder();
            inst fn ApplyThemeStyleSheet(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn AssignICUData() -> bool;
            inst fn AttachAndInsertUIDocumentToVisualTree(uiDocument: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn DetachUIDocument(uiDocument: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn DisposePanel();
            inst fn GetDisplayRect() -> crate::UnityEngine::Rect;
            inst fn GetPanelChangeReceiver() -> __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>;
            inst fn InitializeShaders();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Reset();
            inst fn ResolveScale(targetRect: crate::UnityEngine::Rect, screenDpi: f32) -> f32;
            inst fn SetPanelChangeReceiver(value: __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>);
            inst fn SetScreenToPanelSpaceFunction(screenToPanelSpaceFunction: __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector2>>);
            inst fn SetScreenToPanelSpaceFunction3D(screenToPanelSpaceFunction: __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector3>>);
            inst fn UpdateScreenDPI();
            inst fn _ctor() = ".ctor";
            inst fn get_ScreenDPI() -> f32;
            inst fn get_bindingLogLevel() -> crate::UnityEngine::UIElements::BindingLogLevel;
            inst fn get_clearColor() -> bool;
            inst fn get_clearDepthStencil() -> bool;
            inst fn get_colliderIsTrigger() -> bool;
            inst fn get_colliderUpdateMode() -> crate::UnityEngine::UIElements::ColliderUpdateMode;
            inst fn get_colorClearValue() -> crate::UnityEngine::Color;
            inst fn get_depthClearValue() -> f32;
            inst fn get_disableNoThemeWarning() -> bool;
            inst fn get_dynamicAtlasSettings() -> __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasSettings>;
            inst fn get_fallbackDpi() -> f32;
            inst fn get_isInitialized() -> bool;
            inst fn get_isTransient() -> bool;
            inst fn get_match() -> f32;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            inst fn get_pixelsPerUnit() -> f32;
            inst fn get_referenceDpi() -> f32;
            inst fn get_referenceResolution() -> crate::UnityEngine::Vector2Int;
            inst fn get_referenceSpritePixelsPerUnit() -> f32;
            inst fn get_renderMode() -> crate::UnityEngine::UIElements::PanelRenderMode;
            inst fn get_scale() -> f32;
            inst fn get_scaleMode() -> crate::UnityEngine::UIElements::PanelScaleMode;
            inst fn get_screenMatchMode() -> crate::UnityEngine::UIElements::PanelScreenMatchMode;
            inst fn get_sortingOrder() -> f32;
            inst fn get_targetDisplay() -> i32;
            inst fn get_targetTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_textureSlotCount() -> crate::UnityEngine::UIElements::TextureSlotCount;
            inst fn get_themeStyleSheet() -> __il::Gc<crate::UnityEngine::UIElements::ThemeStyleSheet>;
            inst fn get_vertexBudget() -> u32;
            inst fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn set_ScreenDPI(value: f32);
            inst fn set_bindingLogLevel(value: crate::UnityEngine::UIElements::BindingLogLevel);
            inst fn set_clearColor(value: bool);
            inst fn set_clearDepthStencil(value: bool);
            inst fn set_colliderIsTrigger(value: bool);
            inst fn set_colliderUpdateMode(value: crate::UnityEngine::UIElements::ColliderUpdateMode);
            inst fn set_colorClearValue(value: crate::UnityEngine::Color);
            inst fn set_disableNoThemeWarning(value: bool);
            inst fn set_dynamicAtlasSettings(value: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasSettings>);
            inst fn set_fallbackDpi(value: f32);
            inst fn set_isTransient(value: bool);
            inst fn set_match(value: f32);
            inst fn set_pixelsPerUnit(value: f32);
            inst fn set_referenceDpi(value: f32);
            inst fn set_referenceResolution(value: crate::UnityEngine::Vector2Int);
            inst fn set_referenceSpritePixelsPerUnit(value: f32);
            inst fn set_renderMode(value: crate::UnityEngine::UIElements::PanelRenderMode);
            inst fn set_scale(value: f32);
            inst fn set_scaleMode(value: crate::UnityEngine::UIElements::PanelScaleMode);
            inst fn set_screenMatchMode(value: crate::UnityEngine::UIElements::PanelScreenMatchMode);
            inst fn set_sortingOrder(value: f32);
            inst fn set_targetDisplay(value: i32);
            inst fn set_targetTexture(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn set_textureSlotCount(value: crate::UnityEngine::UIElements::TextureSlotCount);
            inst fn set_themeStyleSheet(value: __il::Gc<crate::UnityEngine::UIElements::ThemeStyleSheet>);
            inst fn set_vertexBudget(value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelSettings+RuntimePanelAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelSettings/RuntimePanelAccess", feature = "UnityEngine+UIElements+PanelSettings+RuntimePanelAccess")]
    class PanelSettings_RuntimePanelAccess: __il::Il2CppObject {
        fields {
            pub m_Settings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
            pub m_RuntimePanel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>,
            pub _isTransient_k__BackingField: bool,
        }
        methods {
            inst fn CreateRelatedRuntimePanel() -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            inst fn DisposePanel();
            inst fn DisposeRelatedPanel();
            inst fn MarkPotentiallyEmpty();
            ctor fn New(settings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>);
            inst fn SetPanelChangeReceiver();
            inst fn SetSortingPriority();
            inst fn SetTargetDisplay();
            inst fn SetTargetTexture();
            inst fn _ctor(settings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>) = ".ctor";
            inst fn get_isInitialized() -> bool;
            inst fn get_isTransient() -> bool;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            inst fn set_isTransient(value: bool);
        }
    }
}
