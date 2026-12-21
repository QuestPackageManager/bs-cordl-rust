use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeManager", feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager")]
    struct ReflectionProbeManager {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Resolution: crate::Unity::Mathematics::int2,
            pub m_AtlasTexture0: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_AtlasTexture1: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_AtlasTexture0Handle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_AtlasAllocator: crate::UnityEngine::Rendering::Universal::BuddyAllocator,
            pub m_Cache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe>>,
            pub m_WarningCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_NeedsUpdate: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_NeedsRemove: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_BoxMax: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_BoxMin: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_ProbePosition: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_MipScaleOffset: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_Rotations: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
        }
        consts {
            k_MaxMipCount: i32 = 7i32;
            k_ReflectionProbeAtlasName: &'static str = "URP Reflection Probe Atlas";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe")]
            pub CachedProbe = crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+ShaderProperties")]
            pub ShaderProperties = crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_ShaderProperties;
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::ReflectionProbeManager;
            inst fn Dispose();
            inst fn GetScaleOffset(level: i32, dataIndex: i32, includePadding: bool, yflip: bool) -> crate::Unity::Mathematics::float4;
            inst fn Init();
            inst fn UpdateGpuData(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>);
            inst fn get_atlasRT() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn get_atlasRTHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeManager/CachedProbe", feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe")]
    struct ReflectionProbeManager_CachedProbe {
        fields {
            pub updateCount: u32,
            pub imageContentsHash: crate::UnityEngine::Hash128,
            pub _cordl_size: i32,
            pub mipCount: i32,
            pub dataIndices: crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe__dataIndices_e__FixedBuffer,
            pub levels: crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe__levels_e__FixedBuffer,
            pub texture: __il::Gc<crate::UnityEngine::Texture>,
            pub lastUsed: i32,
            pub hdrData: crate::UnityEngine::Vector4,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_dataIndices_e__FixedBuffer")]
            pub _dataIndices_e__FixedBuffer = crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe__dataIndices_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_levels_e__FixedBuffer")]
            pub _levels_e__FixedBuffer = crate::UnityEngine::Rendering::Universal::ReflectionProbeManager_CachedProbe__levels_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_dataIndices_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeManager/CachedProbe/<dataIndices>e__FixedBuffer", feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_dataIndices_e__FixedBuffer")]
    struct ReflectionProbeManager_CachedProbe__dataIndices_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<24, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_levels_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeManager/CachedProbe/<levels>e__FixedBuffer", feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+CachedProbe+_levels_e__FixedBuffer")]
    struct ReflectionProbeManager_CachedProbe__levels_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<24, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeManager+ShaderProperties"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeManager/ShaderProperties", feature = "UnityEngine+Rendering+Universal+ReflectionProbeManager+ShaderProperties")]
    class ReflectionProbeManager_ShaderProperties: __il::Il2CppObject {}
}
