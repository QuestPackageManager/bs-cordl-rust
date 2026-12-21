use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Clipping")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Clipping", feature = "UnityEngine+ProBuilder+Clipping")]
    class Clipping: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+Clipping+OutCode")]
            pub OutCode = crate::UnityEngine::ProBuilder::Clipping_OutCode;
        }
        methods {
            static fn ComputeOutCode(rect: crate::UnityEngine::Rect, x: f32, y: f32) -> crate::UnityEngine::ProBuilder::Clipping_OutCode;
            static fn RectContainsLineSegment(rect: crate::UnityEngine::Rect, x0: f32, y0: f32, x1: f32, y1: f32) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Clipping+OutCode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Clipping/OutCode")]
    enum Clipping_OutCode: i32 {
        Bottom = 4i32,
        Inside = 0i32,
        Left = 1i32,
        Right = 2i32,
        Top = 8i32,
    }
}
