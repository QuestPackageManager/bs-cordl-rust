use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+LayoutRebuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "LayoutRebuilder", feature = "UnityEngine+UI+LayoutRebuilder")]
    class LayoutRebuilder: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub m_ToRebuild: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CachedHashFromTransform: i32,
        }
        methods {
            inst fn Clear();
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ForceRebuildLayoutImmediate(layoutRoot: __il::Gc<crate::UnityEngine::RectTransform>);
            virtual(2) fn GetHashCode() -> i32;
            inst fn GraphicUpdateComplete();
            inst fn Initialize(controller: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn IsDestroyed() -> bool;
            inst fn LayoutComplete();
            static fn MarkLayoutForRebuild(rect: __il::Gc<crate::UnityEngine::RectTransform>);
            static fn MarkLayoutRootForRebuild(controller: __il::Gc<crate::UnityEngine::RectTransform>);
            ctor fn New();
            inst fn PerformLayoutCalculation(rect: __il::Gc<crate::UnityEngine::RectTransform>, action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Component>>>);
            inst fn PerformLayoutControl(rect: __il::Gc<crate::UnityEngine::RectTransform>, action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::Component>>>);
            static fn ReapplyDrivenProperties(driven: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            static fn StripDisabledBehavioursFromList(components: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn ValidController(layoutRoot: __il::Gc<crate::UnityEngine::RectTransform>, comps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
        }
    }
}
