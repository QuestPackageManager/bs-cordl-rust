use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Vector2MagnitudeComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "Vector2MagnitudeComparer", feature = "UnityEngine+InputSystem+Utilities+Vector2MagnitudeComparer")]
    struct Vector2MagnitudeComparer, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::Vector2>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(x: crate::UnityEngine::Vector2, y: crate::UnityEngine::Vector2) -> i32;
        }
    }
}
