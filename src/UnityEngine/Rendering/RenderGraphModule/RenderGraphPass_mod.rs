use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphPass", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphPass")]
    class RenderGraphPass: __il::Il2CppObject, contract = RenderGraphPass_Methods {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _index_k__BackingField: i32,
            pub _type_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType,
            pub _customSampler_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub _enableAsyncCompute_k__BackingField: bool,
            pub _allowPassCulling_k__BackingField: bool,
            pub _allowGlobalState_k__BackingField: bool,
            pub _enableFoveatedRasterization_k__BackingField: bool,
            pub _extendedFeatureFlags_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags,
            pub _depthAccess_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess,
            pub _colorBufferAccess_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>,
            pub _colorBufferMaxIndex_k__BackingField: i32,
            pub _hasShadingRateImage_k__BackingField: bool,
            pub _shadingRateAccess_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess,
            pub _hasShadingRateStates_k__BackingField: bool,
            pub _shadingRateFragmentSize_k__BackingField: crate::UnityEngine::Rendering::ShadingRateFragmentSize,
            pub _primitiveShadingRateCombiner_k__BackingField: crate::UnityEngine::Rendering::ShadingRateCombiner,
            pub _fragmentShadingRateCombiner_k__BackingField: crate::UnityEngine::Rendering::ShadingRateCombiner,
            pub _fragmentInputAccess_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>,
            pub _fragmentInputMaxIndex_k__BackingField: i32,
            pub _randomAccessResource_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass_RandomWriteResourceInfo>>,
            pub _randomAccessResourceMaxIndex_k__BackingField: i32,
            pub _generateDebugData_k__BackingField: bool,
            pub _allowRendererListCulling_k__BackingField: bool,
            pub resourceReadLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>>>,
            pub resourceWriteLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>>>,
            pub transientResourceList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>>>,
            pub usedRendererListList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>,
            pub setGlobalsList: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, i32>>>,
            pub useAllGlobalTextures: bool,
            pub implicitReadsList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphPass+RandomWriteResourceInfo")]
            pub RandomWriteResourceInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass_RandomWriteResourceInfo;
        }
        methods {
            inst fn AddResourceRead(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn AddResourceWrite(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn AddTransientResource(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>);
            inst fn AllowGlobalState(value: bool);
            inst fn AllowPassCulling(value: bool);
            inst fn AllowRendererListCulling(value: bool);
            inst fn Clear();
            inst fn ComputeHash(generator: __il::ByRefMut<crate::UnityEngine::Rendering::HashFNV1A32>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            static fn ComputeHashForTextureAccess(generator: __il::ByRefMut<crate::UnityEngine::Rendering::HashFNV1A32>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, textureAccess: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>);
            inst fn ComputeTextureHash(generator: __il::ByRefMut<crate::UnityEngine::Rendering::HashFNV1A32>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            inst fn EnableAsyncCompute(value: bool);
            inst fn EnableFoveatedRasterization(value: bool);
            abstract(4) fn Execute(renderGraphContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn GenerateDebugData(value: bool);
            abstract(7) fn GetRenderFuncHash() -> i32;
            inst fn HasRenderAttachments() -> bool;
            abstract(6) fn HasRenderFunc() -> bool;
            inst fn IsAttachment(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> bool;
            inst fn IsRead(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool;
            inst fn IsTransient(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool;
            inst fn IsWritten(res: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool;
            ctor fn New();
            abstract(5) fn Release(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>);
            inst fn SetColorBuffer(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, index: i32);
            inst fn SetColorBufferRaw(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, index: i32, accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetDepthBuffer(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::DepthAccess);
            inst fn SetDepthBufferRaw(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetExtendedFeatureFlags(value: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags);
            inst fn SetFragmentInputRaw(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, index: i32, accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetRandomWriteResourceRaw(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, index: i32, preserveCounterValue: bool, accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags);
            inst fn SetShadingRateCombiner(stage: crate::UnityEngine::Rendering::ShadingRateCombinerStage, combiner: crate::UnityEngine::Rendering::ShadingRateCombiner);
            inst fn SetShadingRateFragmentSize(shadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize);
            inst fn SetShadingRateImage(shadingRateImage: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32);
            inst fn SetShadingRateImageRaw(shadingRateImage: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn UseRendererList(rendererList: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>);
            inst fn _ctor() = ".ctor";
            inst fn get_allowGlobalState() -> bool;
            inst fn get_allowPassCulling() -> bool;
            inst fn get_allowRendererListCulling() -> bool;
            inst fn get_colorBufferAccess() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>;
            inst fn get_colorBufferMaxIndex() -> i32;
            inst fn get_customSampler() -> __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>;
            inst fn get_depthAccess() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess;
            inst fn get_enableAsyncCompute() -> bool;
            inst fn get_enableFoveatedRasterization() -> bool;
            inst fn get_extendedFeatureFlags() -> crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags;
            inst fn get_fragmentInputAccess() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>;
            inst fn get_fragmentInputMaxIndex() -> i32;
            inst fn get_fragmentShadingRateCombiner() -> crate::UnityEngine::Rendering::ShadingRateCombiner;
            inst fn get_generateDebugData() -> bool;
            inst fn get_hasShadingRateImage() -> bool;
            inst fn get_hasShadingRateStates() -> bool;
            inst fn get_index() -> i32;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_primitiveShadingRateCombiner() -> crate::UnityEngine::Rendering::ShadingRateCombiner;
            inst fn get_randomAccessResource() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass_RandomWriteResourceInfo>>;
            inst fn get_randomAccessResourceMaxIndex() -> i32;
            inst fn get_shadingRateAccess() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess;
            inst fn get_shadingRateFragmentSize() -> crate::UnityEngine::Rendering::ShadingRateFragmentSize;
            inst fn get_type() -> crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType;
            inst fn set_allowGlobalState(value: bool);
            inst fn set_allowPassCulling(value: bool);
            inst fn set_allowRendererListCulling(value: bool);
            inst fn set_colorBufferAccess(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>);
            inst fn set_colorBufferMaxIndex(value: i32);
            inst fn set_customSampler(value: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>);
            inst fn set_depthAccess(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess);
            inst fn set_enableAsyncCompute(value: bool);
            inst fn set_enableFoveatedRasterization(value: bool);
            inst fn set_extendedFeatureFlags(value: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags);
            inst fn set_fragmentInputAccess(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess>>);
            inst fn set_fragmentInputMaxIndex(value: i32);
            inst fn set_fragmentShadingRateCombiner(value: crate::UnityEngine::Rendering::ShadingRateCombiner);
            inst fn set_generateDebugData(value: bool);
            inst fn set_hasShadingRateImage(value: bool);
            inst fn set_hasShadingRateStates(value: bool);
            inst fn set_index(value: i32);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_primitiveShadingRateCombiner(value: crate::UnityEngine::Rendering::ShadingRateCombiner);
            inst fn set_randomAccessResource(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass_RandomWriteResourceInfo>>);
            inst fn set_randomAccessResourceMaxIndex(value: i32);
            inst fn set_shadingRateAccess(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureAccess);
            inst fn set_shadingRateFragmentSize(value: crate::UnityEngine::Rendering::ShadingRateFragmentSize);
            inst fn set_type(value: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphPass+RandomWriteResourceInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphPass/RandomWriteResourceInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphPass+RandomWriteResourceInfo")]
    struct RenderGraphPass_RandomWriteResourceInfo {
        fields {
            pub h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
            pub preserveCounterValue: bool,
        }
    }
}
