use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ITransform")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ITransform", feature = "UnityEngine+UIElements+ITransform")]
    interface ITransform {
        methods {
            virtual(0) fn get_position() -> crate::UnityEngine::Vector3;
            virtual(2) fn get_scale() -> crate::UnityEngine::Vector3;
            virtual(1) fn set_position(value: crate::UnityEngine::Vector3);
        }
    }
}
