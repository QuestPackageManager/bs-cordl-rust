use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGLTFLoader")]
cordl_type! {
    #[il2cpp("", "OVRGLTFLoader", feature = "OVRGLTFLoader")]
    class OVRGLTFLoader: __il::Il2CppObject {
        fields {
            pub m_deferredStream: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::IO::Stream>>>,
            pub m_jsonData: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
            pub m_glbStream: __il::Gc<crate::System::IO::Stream>,
            pub m_Nodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub m_InputAnimationNodes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRGLTFInputNode, __il::Gc<crate::GlobalNamespace::OVRGLTFAnimatinonNode>>>,
            pub m_AnimationLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRGLTFAnimatinonNode>>>>>,
            pub m_morphTargetHandlers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::OVRGLTFAnimationNodeMorphTargetHandler>>>,
            pub m_Shader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_AlphaBlendShader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_TextureQuality: crate::GlobalNamespace::OVRTextureQualityFiltering,
            pub m_TextureMipmapBias: f32,
            pub scene: crate::GlobalNamespace::OVRGLTFScene,
            pub textureUriHandler: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Material>, __il::Gc<crate::UnityEngine::Texture2D>>>,
            pub m_textures: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Texture2D>>>,
            pub m_materials: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Material>>>,
            pub m_processingNodesStart: f32,
            pub _dataAccessor: __il::Gc<crate::GlobalNamespace::OVRGLTFAccessor>,
        }
        consts {
            LoadingMaxTimePerFrame: f32 = 0.014285714f32;
        }
        methods {
            static fn ApplyTextureQuality(qualityLevel: crate::GlobalNamespace::OVRTextureQualityFiltering, destTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>);
            inst fn CreateUnityMaterial(matData: crate::GlobalNamespace::OVRMaterialData, loadMips: bool) -> __il::Gc<crate::UnityEngine::Material>;
            static fn DetectTextureQuality(srcTexture: __il::ByRef<__il::Gc<crate::UnityEngine::Texture2D>>) -> crate::GlobalNamespace::OVRTextureQualityFiltering;
            static fn FlipTriangleIndices(indices: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i32>>>);
            inst fn GetInputNodeType(name: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRGLTFInputNode;
            inst fn InitializeGLBLoad() -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
            inst fn LoadGLB(supportAnimation: bool, loadMips: bool) -> crate::GlobalNamespace::OVRGLTFScene;
            inst fn LoadGLBCoroutine(supportAnimation: bool, loadMips: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn LoadGLTF(supportAnimation: bool, loadMips: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_Func_1_2(deferredStream: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::IO::Stream>>>);
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString0(fileName: __il::Gc<__il::Il2CppString>);
            inst fn ProcessAnimations() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ProcessMaterial(matId: i32) -> crate::GlobalNamespace::OVRMaterialData;
            inst fn ProcessMesh(meshNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>, loadMips: bool) -> crate::GlobalNamespace::OVRMeshData;
            inst fn ProcessNode(nodes: __il::Gc<crate::OVRSimpleJSON::JSONArray>, nodeId: i32, loadMips: bool, parent: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ProcessSkin(skinNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>, renderer: __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>);
            inst fn ProcessTexture(textureId: i32) -> crate::GlobalNamespace::OVRTextureData;
            static fn ReadChunk(glbStream: __il::Gc<crate::System::IO::Stream>, _cordl_type: crate::GlobalNamespace::OVRChunkType) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadMeshAttributes(jsonAttributes: __il::Gc<crate::OVRSimpleJSON::JSONNode>, totalVertexCount: i32, vertexOffset: i32) -> crate::GlobalNamespace::OVRMeshAttributes;
            inst fn SetMipMapBias(loadedTexturesMipmapBiasing: f32);
            inst fn SetModelAlphaBlendShader(shader: __il::Gc<crate::UnityEngine::Shader>);
            inst fn SetModelShader(shader: __il::Gc<crate::UnityEngine::Shader>);
            inst fn SetTextureQualityFiltering(loadedTexturesQuality: crate::GlobalNamespace::OVRTextureQualityFiltering);
            inst fn TranscodeTexture(textureData: __il::ByRefMut<crate::GlobalNamespace::OVRTextureData>);
            static fn ValidateChunk(glbStream: __il::Gc<crate::System::IO::Stream>, _cordl_type: crate::GlobalNamespace::OVRChunkType, chunkLength: __il::ByRefMut<u32>) -> bool;
            static fn ValidateGLB(glbStream: __il::Gc<crate::System::IO::Stream>) -> bool;
            inst fn _LoadGLBCoroutine_b__26_0() -> __il::Gc<crate::OVRSimpleJSON::JSONNode> = "<LoadGLBCoroutine>b__26_0";
            inst fn _ctor_Func_1_2(deferredStream: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::IO::Stream>>>) = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString0(fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
