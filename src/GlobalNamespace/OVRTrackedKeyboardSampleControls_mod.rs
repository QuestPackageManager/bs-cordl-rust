use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTrackedKeyboardSampleControls")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboardSampleControls", feature = "OVRTrackedKeyboardSampleControls")]
    class OVRTrackedKeyboardSampleControls: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub trackedKeyboard: __il::Gc<crate::GlobalNamespace::OVRTrackedKeyboard>,
            pub StartingFocusField: __il::Gc<crate::UnityEngine::UI::InputField>,
            pub NameValue: __il::Gc<crate::UnityEngine::UI::Text>,
            pub ConnectedValue: __il::Gc<crate::UnityEngine::UI::Text>,
            pub StateValue: __il::Gc<crate::UnityEngine::UI::Text>,
            pub SelectKeyboardValue: __il::Gc<crate::UnityEngine::UI::Text>,
            pub TypeValue: __il::Gc<crate::UnityEngine::UI::Text>,
            pub GoodStateColor: crate::UnityEngine::Color,
            pub BadStateColor: crate::UnityEngine::Color,
            pub TrackingToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub ConnectionToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub RemoteKeyboardToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub ShaderButtons: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Button>>>,
        }
        methods {
            inst fn LaunchKeyboardSelection();
            ctor fn New();
            inst fn SetDiffuseShader();
            inst fn SetPresentationMR();
            inst fn SetPresentationOpaque();
            inst fn SetShaderCoroutine(shaderName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SetTrackingEnabled(value: bool);
            inst fn SetUnlitShader();
            inst fn Start();
            inst fn Update();
            inst fn _SetShaderCoroutine_b__19_0() -> bool = "<SetShaderCoroutine>b__19_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
