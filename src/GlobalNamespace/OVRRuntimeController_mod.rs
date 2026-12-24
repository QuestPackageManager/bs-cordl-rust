use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRuntimeController")]
cordl_type! {
    #[il2cpp("", "OVRRuntimeController", feature = "OVRRuntimeController")]
    class OVRRuntimeController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_controller: crate::GlobalNamespace::OVRInput_Controller,
            pub m_controllerModelShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_supportAnimation: bool,
            pub m_controllerObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_controllerModelPath: __il::Gc<__il::Il2CppString>,
            pub m_modelSupported: bool,
            pub m_hasInputFocus: bool,
            pub m_hasInputFocusPrev: bool,
            pub m_controllerConnectedPrev: bool,
            pub m_animationNodes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRGLTFInputNode, __il::Gc<crate::GlobalNamespace::OVRGLTFAnimatinonNode>>>,
        }
        methods {
            inst fn InputFocusAquired();
            inst fn InputFocusLost();
            inst fn IsModelSupported(modelPath: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn LoadControllerModel(modelPath: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateControllerAnimation();
            inst fn UpdateControllerModel() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
