use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer", feature = "UnityEngine+UIElements+IMGUIContainer")]
    class IMGUIContainer: crate::UnityEngine::UIElements::VisualElement {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_OnGUIHandler: __il::Gc<crate::System::Action>,
            pub m_ObjectGUIState: __il::Gc<crate::UnityEngine::ObjectGUIState>,
            pub useOwnerObjectGUIState: bool,
            pub _lastWorldClip_k__BackingField: crate::UnityEngine::Rect,
            pub m_CullingEnabled: bool,
            pub m_IsFocusDelegated: bool,
            pub m_RefreshCachedLayout: bool,
            pub m_Cache: __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>,
            pub m_CachedClippingRect: crate::UnityEngine::Rect,
            pub m_CachedTransform: crate::UnityEngine::Matrix4x4,
            pub m_ContextType: crate::UnityEngine::UIElements::ContextType,
            pub lostFocus: bool,
            pub receivedFocus: bool,
            pub focusChangeDirection: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>,
            pub hasFocusableControls: bool,
            pub newKeyboardFocusControlID: i32,
            pub _focusOnlyIfHasFocusableControls_k__BackingField: bool,
            pub m_GUIGlobals: crate::UnityEngine::UIElements::IMGUIContainer_GUIGlobals,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+IMGUIContainer+GUIGlobals")]
            pub GUIGlobals = crate::UnityEngine::UIElements::IMGUIContainer_GUIGlobals;
            #[cfg(feature = "UnityEngine+UIElements+IMGUIContainer+NotUITKScope")]
            pub NotUITKScope = crate::UnityEngine::UIElements::IMGUIContainer_NotUITKScope;
            #[cfg(feature = "UnityEngine+UIElements+IMGUIContainer+UITKScope")]
            pub UITKScope = crate::UnityEngine::UIElements::IMGUIContainer_UITKScope;
            #[cfg(feature = "UnityEngine+UIElements+IMGUIContainer+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::IMGUIContainer_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+IMGUIContainer+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::IMGUIContainer_UxmlTraits;
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(142) fn Dispose__cordl_bool1(disposeManaged: bool) = "Dispose";
            inst fn DoIMGUIRepaint();
            virtual(137) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            inst fn DoOnGUI(evt: __il::Gc<crate::UnityEngine::Event>, parentTransform: crate::UnityEngine::Matrix4x4, clippingRect: crate::UnityEngine::Rect, isComputingLayout: bool, layoutSize: crate::UnityEngine::Rect, onGUIHandler: __il::Gc<crate::System::Action>, canAffectFocus: bool);
            inst fn GetCurrentClipRect() -> crate::UnityEngine::Rect;
            static fn GetCurrentTransformAndClip(container: __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>, evt: __il::Gc<crate::UnityEngine::Event>, transform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, clipRect: __il::ByRefMut<crate::UnityEngine::Rect>);
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(9) fn HandleEventBubbleUpDisabled(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn HandleIMGUIEvent_Action__cordl_bool1(e: __il::Gc<crate::UnityEngine::Event>, onGUIHandler: __il::Gc<crate::System::Action>, canAffectFocus: bool) -> bool = "HandleIMGUIEvent";
            inst fn HandleIMGUIEvent_Matrix4x4_Rect_Action__cordl_bool2(e: __il::Gc<crate::UnityEngine::Event>, worldTransform: crate::UnityEngine::Matrix4x4, clippingRect: crate::UnityEngine::Rect, onGUIHandler: __il::Gc<crate::System::Action>, canAffectFocus: bool) -> bool = "HandleIMGUIEvent";
            inst fn HandleIMGUIEvent__cordl_bool0(e: __il::Gc<crate::UnityEngine::Event>, canAffectFocus: bool) -> bool = "HandleIMGUIEvent";
            inst fn IsContainerCapturingTheMouse() -> bool;
            static fn IsDockAreaMouseUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            inst fn IsEventInsideLocalWindow(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            inst fn IsLocalEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            inst fn MarkDirtyLayout();
            ctor fn New_0();
            ctor fn New_Action1(onGUIHandler: __il::Gc<crate::System::Action>);
            inst fn OnGenerateVisualContent(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn RestoreGlobals();
            inst fn SaveGlobals();
            inst fn SendEventToIMGUI(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, canAffectFocus: bool, verifyBounds: bool) -> bool;
            inst fn SendEventToIMGUIRaw(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, canAffectFocus: bool, verifyBounds: bool) -> bool;
            inst fn SetFoldoutDepthClass();
            inst fn VerifyBounds(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            inst fn _DoOnGUI_b__61_0() = "<DoOnGUI>b__61_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Action1(onGUIHandler: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn get_cache() -> __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>;
            virtual(18) fn get_canGrabFocus() -> bool;
            inst fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            inst fn get_cullingEnabled() -> bool;
            inst fn get_focusOnlyIfHasFocusableControls() -> bool;
            inst fn get_guiState() -> __il::Gc<crate::UnityEngine::ObjectGUIState>;
            inst fn get_lastWorldClip() -> crate::UnityEngine::Rect;
            inst fn get_layoutMeasuredHeight() -> f32;
            inst fn get_layoutMeasuredWidth() -> f32;
            inst fn get_onGUIHandler() -> __il::Gc<crate::System::Action>;
            inst fn set_contextType(value: crate::UnityEngine::UIElements::ContextType);
            inst fn set_cullingEnabled(value: bool);
            inst fn set_lastWorldClip(value: crate::UnityEngine::Rect);
            inst fn set_onGUIHandler(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer+GUIGlobals")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer/GUIGlobals", feature = "UnityEngine+UIElements+IMGUIContainer+GUIGlobals")]
    struct IMGUIContainer_GUIGlobals {
        fields {
            pub matrix: crate::UnityEngine::Matrix4x4,
            pub color: crate::UnityEngine::Color,
            pub contentColor: crate::UnityEngine::Color,
            pub backgroundColor: crate::UnityEngine::Color,
            pub enabled: bool,
            pub changed: bool,
            pub displayIndex: i32,
            pub pixelsPerPoint: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer+NotUITKScope")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer/NotUITKScope", feature = "UnityEngine+UIElements+IMGUIContainer+NotUITKScope")]
    struct IMGUIContainer_NotUITKScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub wasUITK: bool,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer+UITKScope")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer/UITKScope", feature = "UnityEngine+UIElements+IMGUIContainer+UITKScope")]
    struct IMGUIContainer_UITKScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub wasUITK: bool,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer/UxmlFactory", feature = "UnityEngine+UIElements+IMGUIContainer+UxmlFactory")]
    class IMGUIContainer_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>, __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IMGUIContainer+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IMGUIContainer/UxmlTraits", feature = "UnityEngine+UIElements+IMGUIContainer+UxmlTraits")]
    class IMGUIContainer_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
