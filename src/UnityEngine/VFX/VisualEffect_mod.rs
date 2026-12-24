use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffect")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffect", feature = "UnityEngine+VFX+VisualEffect")]
    class VisualEffect: crate::UnityEngine::Behaviour, marker = UnityObject {
        fields {
            pub m_cachedEventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
            pub outputEventReceived: __il::Gc<crate::System::Action_1<crate::UnityEngine::VFX::VFXOutputEventArgs>>,
        }
        methods {
            inst fn CheckValidVFXEventAttribute(eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>);
            inst fn CreateVFXEventAttribute() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            inst fn GetFloat(nameID: i32) -> f32;
            static fn GetFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> f32;
            inst fn HasBool(nameID: i32) -> bool;
            static fn HasBool_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasFloat_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "HasFloat";
            static fn HasFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasFloat_i32_0(nameID: i32) -> bool = "HasFloat";
            inst fn HasInt(nameID: i32) -> bool;
            static fn HasInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasTexture_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "HasTexture";
            static fn HasTexture_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasTexture_i32_0(nameID: i32) -> bool = "HasTexture";
            inst fn HasUInt_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "HasUInt";
            static fn HasUInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasUInt_i32_0(nameID: i32) -> bool = "HasUInt";
            inst fn HasVector2(nameID: i32) -> bool;
            static fn HasVector2_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector3(nameID: i32) -> bool;
            static fn HasVector3_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector4_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "HasVector4";
            static fn HasVector4_Injected(_unity_self: crate::System::IntPtr, nameID: i32) -> bool;
            inst fn HasVector4_i32_0(nameID: i32) -> bool = "HasVector4";
            static fn InvokeGetCachedEventAttributeForOutputEvent_Internal(source: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn InvokeOutputEventReceived_Internal(source: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, eventNameId: i32);
            ctor fn New();
            inst fn Reinit(sendInitialEventAndPrewarm: bool);
            static fn Reinit_Injected(_unity_self: crate::System::IntPtr, sendInitialEventAndPrewarm: bool);
            inst fn SendEventFromScript(eventNameID: i32, eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>);
            static fn SendEventFromScript_Injected(_unity_self: crate::System::IntPtr, eventNameID: i32, eventAttribute: crate::System::IntPtr);
            inst fn SendEvent_Il2CppString_VFXEventAttribute1(eventName: __il::Gc<__il::Il2CppString>, eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) = "SendEvent";
            inst fn SendEvent_i32_2(eventNameID: i32) = "SendEvent";
            inst fn SendEvent_i32_VFXEventAttribute0(eventNameID: i32, eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) = "SendEvent";
            inst fn SetBool_Il2CppString1(name: __il::Gc<__il::Il2CppString>, b: bool) = "SetBool";
            static fn SetBool_Injected(_unity_self: crate::System::IntPtr, nameID: i32, b: bool);
            inst fn SetBool_i32_0(nameID: i32, b: bool) = "SetBool";
            inst fn SetFloat_Il2CppString1(name: __il::Gc<__il::Il2CppString>, f: f32) = "SetFloat";
            static fn SetFloat_Injected(_unity_self: crate::System::IntPtr, nameID: i32, f: f32);
            inst fn SetFloat_i32_0(nameID: i32, f: f32) = "SetFloat";
            inst fn SetInt(nameID: i32, i: i32);
            static fn SetInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32, i: i32);
            inst fn SetTexture_Il2CppString1(name: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::UnityEngine::Texture>) = "SetTexture";
            static fn SetTexture_Injected(_unity_self: crate::System::IntPtr, nameID: i32, t: crate::System::IntPtr);
            inst fn SetTexture_i32_0(nameID: i32, t: __il::Gc<crate::UnityEngine::Texture>) = "SetTexture";
            inst fn SetUInt_Il2CppString1(name: __il::Gc<__il::Il2CppString>, i: u32) = "SetUInt";
            static fn SetUInt_Injected(_unity_self: crate::System::IntPtr, nameID: i32, i: u32);
            inst fn SetUInt_i32_0(nameID: i32, i: u32) = "SetUInt";
            inst fn SetVector2(nameID: i32, v: crate::UnityEngine::Vector2);
            static fn SetVector2_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn SetVector3(nameID: i32, v: crate::UnityEngine::Vector3);
            static fn SetVector3_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn SetVector4_Il2CppString1(name: __il::Gc<__il::Il2CppString>, v: crate::UnityEngine::Vector4) = "SetVector4";
            static fn SetVector4_Injected(_unity_self: crate::System::IntPtr, nameID: i32, v: __il::ByRef<crate::UnityEngine::Vector4>);
            inst fn SetVector4_i32_0(nameID: i32, v: crate::UnityEngine::Vector4) = "SetVector4";
            inst fn Simulate(stepDeltaTime: f32, stepCount: u32);
            static fn Simulate_Injected(_unity_self: crate::System::IntPtr, stepDeltaTime: f32, stepCount: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_resetSeedOnPlay() -> bool;
            static fn get_resetSeedOnPlay_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_startSeed() -> u32;
            static fn get_startSeed_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_time() -> f32;
            static fn get_time_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_visualEffectAsset() -> __il::Gc<crate::UnityEngine::VFX::VisualEffectAsset>;
            static fn get_visualEffectAsset_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_pause(value: bool);
            static fn set_pause_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_resetSeedOnPlay(value: bool);
            static fn set_resetSeedOnPlay_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_startSeed(value: u32);
            static fn set_startSeed_Injected(_unity_self: crate::System::IntPtr, value: u32);
        }
    }
}
