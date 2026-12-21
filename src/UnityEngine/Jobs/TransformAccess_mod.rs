use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Jobs+TransformAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Jobs", "TransformAccess", feature = "UnityEngine+Jobs+TransformAccess")]
    struct TransformAccess {
        fields {
            pub hierarchy: crate::System::IntPtr,
            pub index: i32,
        }
        methods {
            static fn GetLocalScale(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, r: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetLocalToWorldMatrix(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, m: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn GetPosition(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, p: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetRotation(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, r: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn SetLocalPosition(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, p: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn SetLocalPositionAndRotation(localPosition: crate::UnityEngine::Vector3, localRotation: crate::UnityEngine::Quaternion);
            static fn SetLocalPositionAndRotation_Internal(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, localPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, localRotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn SetLocalRotation(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, r: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn SetLocalScale(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, r: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn SetPosition(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, p: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn SetPositionAndRotation(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            static fn SetPositionAndRotation_Internal(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            static fn SetRotation(access: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccess>, r: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn get_isValid() -> bool;
            inst fn get_localScale() -> crate::UnityEngine::Vector3;
            inst fn get_localToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn set_localPosition(value: crate::UnityEngine::Vector3);
            inst fn set_localRotation(value: crate::UnityEngine::Quaternion);
            inst fn set_localScale(value: crate::UnityEngine::Vector3);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
        }
    }
}
