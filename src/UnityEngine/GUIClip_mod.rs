use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIClip")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIClip", feature = "UnityEngine+GUIClip")]
    class GUIClip: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+GUIClip+ParentClipScope")]
            pub ParentClipScope = crate::UnityEngine::GUIClip_ParentClipScope;
        }
        methods {
            static fn GetMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn GetMatrix_Injected(ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Internal_GetCount() -> i32;
            static fn Internal_Pop();
            static fn Internal_PopParentClip();
            static fn Internal_Push(screenRect: crate::UnityEngine::Rect, scrollOffset: crate::UnityEngine::Vector2, renderOffset: crate::UnityEngine::Vector2, resetOffset: bool);
            static fn Internal_PushParentClip_Injected(renderTransform: __il::ByRef<crate::UnityEngine::Matrix4x4>, inputTransform: __il::ByRef<crate::UnityEngine::Matrix4x4>, clipRect: __il::ByRef<crate::UnityEngine::Rect>);
            static fn Internal_PushParentClip_Matrix4x4_Rect1(renderTransform: crate::UnityEngine::Matrix4x4, inputTransform: crate::UnityEngine::Matrix4x4, clipRect: crate::UnityEngine::Rect) = "Internal_PushParentClip";
            static fn Internal_PushParentClip_Rect0(objectTransform: crate::UnityEngine::Matrix4x4, clipRect: crate::UnityEngine::Rect) = "Internal_PushParentClip";
            static fn Internal_Push_Injected(screenRect: __il::ByRef<crate::UnityEngine::Rect>, scrollOffset: __il::ByRef<crate::UnityEngine::Vector2>, renderOffset: __il::ByRef<crate::UnityEngine::Vector2>, resetOffset: bool);
            static fn Push(screenRect: crate::UnityEngine::Rect, scrollOffset: crate::UnityEngine::Vector2, renderOffset: crate::UnityEngine::Vector2, resetOffset: bool);
            static fn SetMatrix(m: crate::UnityEngine::Matrix4x4);
            static fn SetMatrix_Injected(m: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn get_visibleRect() -> crate::UnityEngine::Rect;
            static fn get_visibleRect_Injected(ret: __il::ByRefMut<crate::UnityEngine::Rect>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUIClip+ParentClipScope")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIClip/ParentClipScope", feature = "UnityEngine+GUIClip+ParentClipScope")]
    struct GUIClip_ParentClipScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Disposed: bool,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(objectTransform: crate::UnityEngine::Matrix4x4, clipRect: crate::UnityEngine::Rect) = ".ctor";
        }
    }
}
