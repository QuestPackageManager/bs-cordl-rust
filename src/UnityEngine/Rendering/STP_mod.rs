use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP", feature = "UnityEngine+Rendering+STP")]
    class STP: __il::Il2CppObject {
        consts {
            kMaxPerViewConfigs: i32 = 2i32;
            kNumDebugViews: i32 = 6i32;
            kNumHistoryTextureTypes: i32 = 4i32;
            kTotalSetupViewConstantsCount: i32 = 16i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+STP+Config")]
            pub Config = crate::UnityEngine::Rendering::STP_Config;
            #[cfg(feature = "UnityEngine+Rendering+STP+HistoryContext")]
            pub HistoryContext = crate::UnityEngine::Rendering::STP_HistoryContext;
            #[cfg(feature = "UnityEngine+Rendering+STP+HistoryTextureType")]
            pub HistoryTextureType = crate::UnityEngine::Rendering::STP_HistoryTextureType;
            #[cfg(feature = "UnityEngine+Rendering+STP+HistoryUpdateInfo")]
            pub HistoryUpdateInfo = crate::UnityEngine::Rendering::STP_HistoryUpdateInfo;
            #[cfg(feature = "UnityEngine+Rendering+STP+PerViewConfig")]
            pub PerViewConfig = crate::UnityEngine::Rendering::STP_PerViewConfig;
            #[cfg(feature = "UnityEngine+Rendering+STP+PreTaaData")]
            pub PreTaaData = crate::UnityEngine::Rendering::STP_PreTaaData;
            #[cfg(feature = "UnityEngine+Rendering+STP+ProfileId")]
            pub ProfileId = crate::UnityEngine::Rendering::STP_ProfileId;
            #[cfg(feature = "UnityEngine+Rendering+STP+RuntimeResources")]
            pub RuntimeResources = crate::UnityEngine::Rendering::STP_RuntimeResources;
            #[cfg(feature = "UnityEngine+Rendering+STP+SetupData")]
            pub SetupData = crate::UnityEngine::Rendering::STP_SetupData;
            #[cfg(feature = "UnityEngine+Rendering+STP+ShaderKeywords")]
            pub ShaderKeywords = crate::UnityEngine::Rendering::STP_ShaderKeywords;
            #[cfg(feature = "UnityEngine+Rendering+STP+ShaderResources")]
            pub ShaderResources = crate::UnityEngine::Rendering::STP_ShaderResources;
            #[cfg(feature = "UnityEngine+Rendering+STP+StpConstantBufferData")]
            pub StpConstantBufferData = crate::UnityEngine::Rendering::STP_StpConstantBufferData;
            #[cfg(feature = "UnityEngine+Rendering+STP+StpSetupPerViewConstants")]
            pub StpSetupPerViewConstants = crate::UnityEngine::Rendering::STP_StpSetupPerViewConstants;
            #[cfg(feature = "UnityEngine+Rendering+STP+TaaData")]
            pub TaaData = crate::UnityEngine::Rendering::STP_TaaData;
        }
        methods {
            static fn CalculateConvergenceTextureSize(historyTextureSize: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int;
            static fn CalculateMotionScale(deltaTime: f32, lastDeltaTime: f32) -> f32;
            static fn ComputeHistoryHash(info: __il::ByRefMut<crate::UnityEngine::Rendering::STP_HistoryUpdateInfo>) -> crate::UnityEngine::Hash128;
            static fn Execute(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, config: __il::ByRefMut<crate::UnityEngine::Rendering::STP_Config>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            static fn ExtractRotation(input: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            static fn IsSupported() -> bool;
            static fn Jit16(frameIndex: i32) -> crate::UnityEngine::Vector2;
            static fn PackVector2ToInt(value: crate::UnityEngine::Vector2) -> i32;
            static fn PopulateConstantData(config: __il::ByRefMut<crate::UnityEngine::Rendering::STP_Config>, constants: __il::ByRefMut<crate::UnityEngine::Rendering::STP_StpConstantBufferData>);
            static fn UseTexture(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>, texture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            static fn get_debugViewDescriptions() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIContent>>>;
            static fn get_debugViewIndices() -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn get_perViewConfigs() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::STP_PerViewConfig>>;
            static fn set_perViewConfigs(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::STP_PerViewConfig>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+Config")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/Config", feature = "UnityEngine+Rendering+STP+Config")]
    struct STP_Config {
        fields {
            pub noiseTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputStencil: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub historyContext: __il::Gc<crate::UnityEngine::Rendering::STP_HistoryContext>,
            pub enableHwDrs: bool,
            pub enableTexArray: bool,
            pub enableMotionScaling: bool,
            pub nearPlane: f32,
            pub farPlane: f32,
            pub frameIndex: i32,
            pub hasValidHistory: bool,
            pub stencilMask: i32,
            pub debugViewIndex: i32,
            pub deltaTime: f32,
            pub lastDeltaTime: f32,
            pub currentImageSize: crate::UnityEngine::Vector2Int,
            pub priorImageSize: crate::UnityEngine::Vector2Int,
            pub outputImageSize: crate::UnityEngine::Vector2Int,
            pub numActiveViews: i32,
            pub perViewConfigs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::STP_PerViewConfig>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+HistoryContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/HistoryContext", feature = "UnityEngine+Rendering+STP+HistoryContext")]
    class STP_HistoryContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub m_hash: crate::UnityEngine::Hash128,
        }
        methods {
            inst fn Dispose();
            inst fn GetCurrentHistoryTexture(historyType: crate::UnityEngine::Rendering::STP_HistoryTextureType, frameIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetPreviousHistoryTexture(historyType: crate::UnityEngine::Rendering::STP_HistoryTextureType, frameIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            ctor fn New();
            inst fn Update(info: __il::ByRefMut<crate::UnityEngine::Rendering::STP_HistoryUpdateInfo>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+HistoryTextureType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/HistoryTextureType")]
    enum STP_HistoryTextureType: i32 {
        Convergence = 2i32,
        Count = 4i32,
        DepthMotion = 0i32,
        Feedback = 3i32,
        Luma = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+HistoryUpdateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/HistoryUpdateInfo", feature = "UnityEngine+Rendering+STP+HistoryUpdateInfo")]
    struct STP_HistoryUpdateInfo {
        fields {
            pub preUpscaleSize: crate::UnityEngine::Vector2Int,
            pub postUpscaleSize: crate::UnityEngine::Vector2Int,
            pub useHwDrs: bool,
            pub useTexArray: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+PerViewConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/PerViewConfig", feature = "UnityEngine+Rendering+STP+PerViewConfig")]
    struct STP_PerViewConfig {
        fields {
            pub currentProj: crate::UnityEngine::Matrix4x4,
            pub lastProj: crate::UnityEngine::Matrix4x4,
            pub lastLastProj: crate::UnityEngine::Matrix4x4,
            pub currentView: crate::UnityEngine::Matrix4x4,
            pub lastView: crate::UnityEngine::Matrix4x4,
            pub lastLastView: crate::UnityEngine::Matrix4x4,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+PreTaaData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/PreTaaData", feature = "UnityEngine+Rendering+STP+PreTaaData")]
    class STP_PreTaaData: __il::Il2CppObject {
        fields {
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelIndex: i32,
            pub viewCount: i32,
            pub dispatchSize: crate::UnityEngine::Vector2Int,
            pub noiseTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateConvergence: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateWeights: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub luma: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub convergence: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+ProfileId")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/ProfileId")]
    enum STP_ProfileId: i32 {
        StpPreTaa = 1i32,
        StpSetup = 0i32,
        StpTaa = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+RuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/RuntimeResources", feature = "UnityEngine+Rendering+STP+RuntimeResources")]
    class STP_RuntimeResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_setupCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_preTaaCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_taaCS: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_preTaaCS() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_setupCS() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_taaCS() -> __il::Gc<crate::UnityEngine::ComputeShader>;
            inst fn get_version() -> i32;
            inst fn set_preTaaCS(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_setupCS(value: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn set_taaCS(value: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+SetupData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/SetupData", feature = "UnityEngine+Rendering+STP+SetupData")]
    class STP_SetupData: __il::Il2CppObject {
        fields {
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelIndex: i32,
            pub viewCount: i32,
            pub dispatchSize: crate::UnityEngine::Vector2Int,
            pub constantBufferData: crate::UnityEngine::Rendering::STP_StpConstantBufferData,
            pub noiseTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub inputStencil: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateConvergence: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub priorDepthMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub priorLuma: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub luma: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub priorFeedback: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub priorConvergence: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+ShaderKeywords")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/ShaderKeywords", feature = "UnityEngine+Rendering+STP+ShaderKeywords")]
    class STP_ShaderKeywords: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+ShaderResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/ShaderResources", feature = "UnityEngine+Rendering+STP+ShaderResources")]
    class STP_ShaderResources: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+StpConstantBufferData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/StpConstantBufferData", feature = "UnityEngine+Rendering+STP+StpConstantBufferData")]
    struct STP_StpConstantBufferData {
        fields {
            pub _StpCommonConstant: crate::UnityEngine::Vector4,
            pub _StpSetupConstants0: crate::UnityEngine::Vector4,
            pub _StpSetupConstants1: crate::UnityEngine::Vector4,
            pub _StpSetupConstants2: crate::UnityEngine::Vector4,
            pub _StpSetupConstants3: crate::UnityEngine::Vector4,
            pub _StpSetupConstants4: crate::UnityEngine::Vector4,
            pub _StpSetupConstants5: crate::UnityEngine::Vector4,
            pub _StpSetupPerViewConstants: crate::UnityEngine::Rendering::STP_StpConstantBufferData___StpSetupPerViewConstants_e__FixedBuffer,
            pub _StpDilConstants0: crate::UnityEngine::Vector4,
            pub _StpTaaConstants0: crate::UnityEngine::Vector4,
            pub _StpTaaConstants1: crate::UnityEngine::Vector4,
            pub _StpTaaConstants2: crate::UnityEngine::Vector4,
            pub _StpTaaConstants3: crate::UnityEngine::Vector4,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+STP+StpConstantBufferData+__StpSetupPerViewConstants_e__FixedBuffer")]
            pub __StpSetupPerViewConstants_e__FixedBuffer = crate::UnityEngine::Rendering::STP_StpConstantBufferData___StpSetupPerViewConstants_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+STP+StpConstantBufferData+__StpSetupPerViewConstants_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/StpConstantBufferData/<_StpSetupPerViewConstants>e__FixedBuffer", feature = "UnityEngine+Rendering+STP+StpConstantBufferData+__StpSetupPerViewConstants_e__FixedBuffer")]
    struct STP_StpConstantBufferData___StpSetupPerViewConstants_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<252, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+StpSetupPerViewConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/StpSetupPerViewConstants")]
    enum STP_StpSetupPerViewConstants: i32 {
        Count = 8i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+STP+TaaData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "STP/TaaData", feature = "UnityEngine+Rendering+STP+TaaData")]
    class STP_TaaData: __il::Il2CppObject {
        fields {
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelIndex: i32,
            pub viewCount: i32,
            pub dispatchSize: crate::UnityEngine::Vector2Int,
            pub noiseTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub intermediateWeights: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub priorFeedback: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub convergence: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub feedback: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub output: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
