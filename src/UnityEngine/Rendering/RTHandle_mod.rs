use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RTHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RTHandle", feature = "UnityEngine+Rendering+RTHandle")]
    class RTHandle: __il::Il2CppObject {
        fields {
            pub m_Owner: __il::Gc<crate::UnityEngine::Rendering::RTHandleSystem>,
            pub m_RT: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_ExternalTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub m_NameID: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub m_EnableMSAA: bool,
            pub m_EnableRandomWrite: bool,
            pub m_EnableHWDynamicScale: bool,
            pub m_RTHasOwnership: bool,
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_UseCustomHandleScales: bool,
            pub m_CustomHandleProperties: crate::UnityEngine::Rendering::RTHandleProperties,
            pub _scaleFactor_k__BackingField: crate::UnityEngine::Vector2,
            pub scaleFunc: __il::Gc<crate::UnityEngine::Rendering::ScaleFunc>,
            pub _useScaling_k__BackingField: bool,
            pub _referenceSize_k__BackingField: crate::UnityEngine::Vector2Int,
        }
        methods {
            inst fn ClearCustomHandleProperties();
            inst fn CopyToFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, residencyFraction: f32, flags: crate::UnityEngine::Rendering::FastMemoryFlags);
            inst fn GetInstanceID() -> i32;
            inst fn GetScaledSize_1() -> crate::UnityEngine::Vector2Int = "GetScaledSize";
            inst fn GetScaledSize_Vector2Int0(refSize: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int = "GetScaledSize";
            ctor fn New(owner: __il::Gc<crate::UnityEngine::Rendering::RTHandleSystem>);
            inst fn Release();
            inst fn SetCustomHandleProperties(properties: __il::ByRef<crate::UnityEngine::Rendering::RTHandleProperties>);
            inst fn SetRenderTexture(rt: __il::Gc<crate::UnityEngine::RenderTexture>, transferOwnership: bool);
            inst fn SetTexture_RenderTargetIdentifier1(tex: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "SetTexture";
            inst fn SetTexture_Texture0(tex: __il::Gc<crate::UnityEngine::Texture>) = "SetTexture";
            inst fn SwitchOutFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, copyContents: bool);
            inst fn SwitchToFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, residencyFraction: f32, flags: crate::UnityEngine::Rendering::FastMemoryFlags, copyContents: bool);
            inst fn _ctor(owner: __il::Gc<crate::UnityEngine::Rendering::RTHandleSystem>) = ".ctor";
            inst fn get_externalTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_isMSAAEnabled() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_nameID() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_referenceSize() -> crate::UnityEngine::Vector2Int;
            inst fn get_rt() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_rtHandleProperties() -> crate::UnityEngine::Rendering::RTHandleProperties;
            inst fn get_scaleFactor() -> crate::UnityEngine::Vector2;
            inst fn get_useScaling() -> bool;
            static fn op_Implicit_RTHandle0(handle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Implicit_RTHandle1(handle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> __il::Gc<crate::UnityEngine::Texture> = "op_Implicit";
            static fn op_Implicit_RTHandle2(handle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> __il::Gc<crate::UnityEngine::RenderTexture> = "op_Implicit";
            inst fn set_referenceSize(value: crate::UnityEngine::Vector2Int);
            inst fn set_scaleFactor(value: crate::UnityEngine::Vector2);
            inst fn set_useScaling(value: bool);
        }
    }
}
