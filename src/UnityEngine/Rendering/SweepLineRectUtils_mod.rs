use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SweepLineRectUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SweepLineRectUtils", feature = "UnityEngine+Rendering+SweepLineRectUtils")]
    class SweepLineRectUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+SweepLineRectUtils+ActiveComparer")]
            pub ActiveComparer = crate::UnityEngine::Rendering::SweepLineRectUtils_ActiveComparer;
            #[cfg(feature = "UnityEngine+Rendering+SweepLineRectUtils+EventComparer")]
            pub EventComparer = crate::UnityEngine::Rendering::SweepLineRectUtils_EventComparer;
        }
        methods {
            static fn CalculateRectUnionArea_Il2CppArray_Il2CppArray_i32_1(eventsBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, activeBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, eventCount: i32) -> f32 = "CalculateRectUnionArea";
            static fn CalculateRectUnionArea_List_1_0(rects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rect>>) -> f32 = "CalculateRectUnionArea";
            static fn InsertEvents(rect: __il::ByRef<crate::UnityEngine::Rect>, eventsBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, eventCount: __il::ByRefMut<i32>);
            static fn MergeLengthY(activeBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, count: i32) -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SweepLineRectUtils+ActiveComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SweepLineRectUtils/ActiveComparer", feature = "UnityEngine+Rendering+SweepLineRectUtils+ActiveComparer")]
    struct SweepLineRectUtils_ActiveComparer, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::Vector2>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SweepLineRectUtils+EventComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SweepLineRectUtils/EventComparer", feature = "UnityEngine+Rendering+SweepLineRectUtils+EventComparer")]
    struct SweepLineRectUtils_EventComparer, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::Vector4>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4) -> i32;
        }
    }
}
