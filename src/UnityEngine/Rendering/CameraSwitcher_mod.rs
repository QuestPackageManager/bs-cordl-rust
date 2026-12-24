use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraSwitcher")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraSwitcher", feature = "UnityEngine+Rendering+CameraSwitcher")]
    class CameraSwitcher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Cameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_CurrentCameraIndex: i32,
            pub m_OriginalCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_OriginalCameraPosition: crate::UnityEngine::Vector3,
            pub m_OriginalCameraRotation: crate::UnityEngine::Quaternion,
            pub m_CurrentCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_CameraNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIContent>>>,
            pub m_CameraIndices: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_DebugEntry: __il::Gc<crate::UnityEngine::Rendering::DebugUI_EnumField>,
            pub m_DebugEntryEnumIndex: i32,
        }
        methods {
            inst fn GetCameraCount() -> i32;
            inst fn GetNextCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SetCameraIndex(index: i32);
            inst fn _OnEnable_b__10_0() -> i32 = "<OnEnable>b__10_0";
            inst fn _OnEnable_b__10_1(value: i32) = "<OnEnable>b__10_1";
            inst fn _OnEnable_b__10_2() -> i32 = "<OnEnable>b__10_2";
            inst fn _OnEnable_b__10_3(value: i32) = "<OnEnable>b__10_3";
            inst fn _ctor() = ".ctor";
        }
    }
}
