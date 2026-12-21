use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Vector3MagnitudeComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "Vector3MagnitudeComparer", feature = "UnityEngine+InputSystem+Utilities+Vector3MagnitudeComparer")]
    struct Vector3MagnitudeComparer, default = zeroed {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::Vector3>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Compare(x: crate::UnityEngine::Vector3, y: crate::UnityEngine::Vector3) -> i32;
        }
    }
}
