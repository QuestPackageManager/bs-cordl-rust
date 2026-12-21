use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+GraphicRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GraphicRegistry", feature = "UnityEngine+UI+GraphicRegistry")]
    class GraphicRegistry: __il::Il2CppObject {
        fields {
            pub m_Graphics: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Canvas>, __il::Gc<crate::UnityEngine::UI::Collections::IndexedSet_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>>>,
            pub m_RaycastableGraphics: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Canvas>, __il::Gc<crate::UnityEngine::UI::Collections::IndexedSet_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>>>,
        }
        methods {
            static fn DisableGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            static fn DisableRaycastGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            static fn GetGraphicsForCanvas(canvas: __il::Gc<crate::UnityEngine::Canvas>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>;
            static fn GetRaycastableGraphicsForCanvas(canvas: __il::Gc<crate::UnityEngine::Canvas>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>;
            ctor fn New();
            static fn RegisterGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            static fn RegisterRaycastGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            static fn UnregisterGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            static fn UnregisterRaycastGraphicForCanvas(c: __il::Gc<crate::UnityEngine::Canvas>, graphic: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::UI::GraphicRegistry>;
        }
    }
}
