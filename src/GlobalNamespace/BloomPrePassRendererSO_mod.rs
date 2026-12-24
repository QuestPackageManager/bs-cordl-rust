use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassRendererSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererSO", feature = "BloomPrePassRendererSO")]
    class BloomPrePassRendererSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _preallocationData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO_PreallocationData>>>,
            pub _computeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _lightsRenderingData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>, __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO_LightsRenderingData>>>,
            pub _initialized: bool,
            pub _isPreallocationPending: bool,
            pub _blackTexture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        types {
            #[cfg(feature = "BloomPrePassRendererSO+InputData")]
            pub InputData = crate::GlobalNamespace::BloomPrePassRendererSO_InputData;
            #[cfg(feature = "BloomPrePassRendererSO+LightsRenderingData")]
            pub LightsRenderingData = crate::GlobalNamespace::BloomPrePassRendererSO_LightsRenderingData;
            #[cfg(feature = "BloomPrePassRendererSO+PreallocationData")]
            pub PreallocationData = crate::GlobalNamespace::BloomPrePassRendererSO_PreallocationData;
        }
        methods {
            inst fn Cleanup();
            static fn ComputeStereoCameraEyeOffsets(leftEyeProjectionMatrix: crate::UnityEngine::Matrix4x4, rightEyeProjectionMatrix: crate::UnityEngine::Matrix4x4, prepassProjection: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Vector4;
            inst fn CreateBloomPrePassRenderTextureIfNeeded(renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>, bloomPrePassParams: __il::Gc<crate::GlobalNamespace::IBloomPrePassParams>) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn DisableBloomFog();
            inst fn EnableBloomFog();
            static fn GetCameraParams_Camera1(camera: __il::Gc<crate::UnityEngine::Camera>, projectionMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, stereoCameraEyeOffsets: __il::ByRefMut<crate::UnityEngine::Vector4>) = "GetCameraParams";
            static fn GetCameraParams_UniversalCameraData0(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, projectionMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, stereoCameraEyeOffsets: __il::ByRefMut<crate::UnityEngine::Vector4>) = "GetCameraParams";
            inst fn Init();
            static fn MatrixLerp(from: crate::UnityEngine::Matrix4x4, to: crate::UnityEngine::Matrix4x4, t: f32) -> crate::UnityEngine::Matrix4x4;
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn PreallocateLightsRenderingData();
            inst fn PrepareLightsMeshRendering(lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>, data: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO_LightsRenderingData>, numberOfLights: i32);
            inst fn RenderAllLights(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4, linesWidth: f32);
            inst fn RenderAndSetData(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraPos: crate::UnityEngine::Vector3, projectionMatrix: crate::UnityEngine::Matrix4x4, viewMatrix: crate::UnityEngine::Matrix4x4, stereoCameraEyeOffsets: crate::UnityEngine::Vector4, bloomPrePassParams: __il::Gc<crate::GlobalNamespace::IBloomPrePassParams>, tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>, lightsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, textureToScreenRatio: __il::ByRefMut<crate::UnityEngine::Vector2>, toneMapping: __il::ByRefMut<crate::GlobalNamespace::ToneMapping>);
            static fn SetDataToShaders(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, stereoCameraEyeOffsets: crate::UnityEngine::Vector4, textureToScreenRatio: crate::UnityEngine::Vector2, toneMapping: crate::GlobalNamespace::ToneMapping);
            inst fn UpdateBloomFogParams();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRendererSO+InputData")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererSO/InputData", feature = "BloomPrePassRendererSO+InputData")]
    struct BloomPrePassRendererSO_InputData {
        fields {
            pub limitAlpha: f32,
            pub useCollision: f32,
            pub minAlpha: f32,
            pub maxAlpha: f32,
            pub startAlpha: f32,
            pub endAlpha: f32,
            pub length: f32,
            pub calculatedLength: f32,
            pub multiplyLengthByAlphaBloomFogMultiplier: f32,
            pub multiplyLengthByAlphaMultiplier: f32,
            pub center: f32,
            pub lightWidthMultiplier: f32,
            pub startWidth: f32,
            pub endWidth: f32,
            pub boostToWhite: f32,
            pub bloomFogIntensityMultiplier: f32,
            pub color: crate::UnityEngine::Color,
            pub localToWorldMatrix: crate::UnityEngine::Matrix4x4,
        }
        methods {
            static fn GetSize() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRendererSO+LightsRenderingData")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererSO/LightsRenderingData", feature = "BloomPrePassRendererSO+LightsRenderingData")]
    class BloomPrePassRendererSO_LightsRenderingData: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub subMeshDescriptor: crate::UnityEngine::Rendering::SubMeshDescriptor,
            pub vertexDataBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub inputDataBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub inputData: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BloomPrePassRendererSO_InputData>>,
            pub computeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub computeShaderKernel: i32,
            pub computeShaderGroupSize: i32,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn Prepare(numberOfLights: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRendererSO+PreallocationData")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererSO/PreallocationData", feature = "BloomPrePassRendererSO+PreallocationData")]
    class BloomPrePassRendererSO_PreallocationData: __il::Il2CppObject {
        fields {
            pub lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>,
            pub preallocateCount: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
