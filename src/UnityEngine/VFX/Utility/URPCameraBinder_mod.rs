use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+URPCameraBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "URPCameraBinder", feature = "UnityEngine+VFX+Utility+URPCameraBinder")]
    class URPCameraBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub AdditionalData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
            pub CameraProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Position: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Angles: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Scale: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_FieldOfView: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_NearPlane: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_FarPlane: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_AspectRatio: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Dimensions: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_ScaledDimensions: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_DepthBuffer: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_ColorBuffer: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Orthographic: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_OrthographicSize: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_LensShift: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(8) fn OnDisable();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            static fn RequestHistoryAccess(access: __il::Gc<crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker>);
            inst fn SetCameraProperty(name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateSubProperties();
            inst fn _ctor() = ".ctor";
        }
    }
}
