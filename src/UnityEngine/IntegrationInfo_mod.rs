use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo", feature = "UnityEngine+IntegrationInfo")]
    struct IntegrationInfo, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<312, u32>,
        }
        consts {
            k_FallbackIntegrationId: u32 = 3737844653u32;
            k_InvalidID: u32 = 0u32;
        }
        types {
            #[cfg(feature = "UnityEngine+IntegrationInfo+SupportedUnityFeatures")]
            pub SupportedUnityFeatures = crate::UnityEngine::IntegrationInfo_SupportedUnityFeatures;
            #[cfg(feature = "UnityEngine+IntegrationInfo+_m_Desc_e__FixedBuffer")]
            pub _m_Desc_e__FixedBuffer = crate::UnityEngine::IntegrationInfo__m_Desc_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+IntegrationInfo+_m_IntegrationVersion_e__FixedBuffer")]
            pub _m_IntegrationVersion_e__FixedBuffer = crate::UnityEngine::IntegrationInfo__m_IntegrationVersion_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+IntegrationInfo+_m_Name_e__FixedBuffer")]
            pub _m_Name_e__FixedBuffer = crate::UnityEngine::IntegrationInfo__m_Name_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+IntegrationInfo+_m_SdkVersion_e__FixedBuffer")]
            pub _m_SdkVersion_e__FixedBuffer = crate::UnityEngine::IntegrationInfo__m_SdkVersion_e__FixedBuffer;
        }
        methods {
            inst fn get_description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_id() -> u32;
            inst fn get_isExperimental() -> bool;
            inst fn get_isFallback() -> bool;
            inst fn get_limit() -> crate::UnityEngine::IntegrationLimits;
            inst fn get_majorVersion() -> u16;
            inst fn get_minorVersion() -> u16;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_patchVersion() -> u16;
            inst fn get_sDKMajorVersion() -> u16;
            inst fn get_sDKMinorVersion() -> u16;
            inst fn get_sDKPatchVersion() -> u16;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo+SupportedUnityFeatures")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo/SupportedUnityFeatures")]
    enum IntegrationInfo_SupportedUnityFeatures: i32 {
        ArticulationSupport = 8i32,
        CharacterControllerSupport = 64i32,
        DynamicsSupport = 2i32,
        ImmediateModeSupport = 16i32,
        None = 0i32,
        SDKVisualDebuggerSupport = 4i32,
        VehicleSupport = 32i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo+_m_Desc_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo/<m_Desc>e__FixedBuffer", feature = "UnityEngine+IntegrationInfo+_m_Desc_e__FixedBuffer")]
    struct IntegrationInfo__m_Desc_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<219, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo+_m_IntegrationVersion_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo/<m_IntegrationVersion>e__FixedBuffer", feature = "UnityEngine+IntegrationInfo+_m_IntegrationVersion_e__FixedBuffer")]
    struct IntegrationInfo__m_IntegrationVersion_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u16,
            __cordl_padding: crate::__cordl::Padding<4, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo+_m_Name_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo/<m_Name>e__FixedBuffer", feature = "UnityEngine+IntegrationInfo+_m_Name_e__FixedBuffer")]
    struct IntegrationInfo__m_Name_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationInfo+_m_SdkVersion_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationInfo/<m_SdkVersion>e__FixedBuffer", feature = "UnityEngine+IntegrationInfo+_m_SdkVersion_e__FixedBuffer")]
    struct IntegrationInfo__m_SdkVersion_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u16,
            __cordl_padding: crate::__cordl::Padding<4, u8>,
        }
    }
}
