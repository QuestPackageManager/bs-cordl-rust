use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureProcessor3DBehaviour")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3DBehaviour", feature = "TextureProcessor3DBehaviour")]
    class TextureProcessor3DBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub computeKernelA: f32,
            pub computeKernelB: f32,
            pub computeKernelC: f32,
            pub computeKernelD: f32,
            pub inputTextureIndexA: f32,
            pub inputTextureIndexB: f32,
            pub inputTextureIndexC: f32,
            pub inputTextureIndexD: f32,
            pub speedA: f32,
            pub speedB: f32,
            pub speedC: f32,
            pub speedD: f32,
            pub spatialScaleA: f32,
            pub spatialScaleB: f32,
            pub spatialScaleC: f32,
            pub spatialScaleD: f32,
            pub phaseA: f32,
            pub phaseB: f32,
            pub phaseC: f32,
            pub phaseD: f32,
            pub param2A: f32,
            pub param2B: f32,
            pub param2C: f32,
            pub param2D: f32,
            pub param1A: f32,
            pub param1B: f32,
            pub param1C: f32,
            pub param1D: f32,
            pub _initialized: bool,
            pub _originalComputeKernelA: f32,
            pub _originalComputeKernelB: f32,
            pub _originalComputeKernelC: f32,
            pub _originalComputeKernelD: f32,
            pub _originalInputTextureIndexA: f32,
            pub _originalInputTextureIndexB: f32,
            pub _originalInputTextureIndexC: f32,
            pub _originalInputTextureIndexD: f32,
            pub _originalSpeedA: f32,
            pub _originalSpeedB: f32,
            pub _originalSpeedC: f32,
            pub _originalSpeedD: f32,
            pub _originalSpatialScaleA: f32,
            pub _originalSpatialScaleB: f32,
            pub _originalSpatialScaleC: f32,
            pub _originalSpatialScaleD: f32,
            pub _phaseA: f32,
            pub _phaseB: f32,
            pub _phaseC: f32,
            pub _phaseD: f32,
            pub _param2A: f32,
            pub _param2B: f32,
            pub _param2C: f32,
            pub _param2D: f32,
            pub _param1A: f32,
            pub _param1B: f32,
            pub _param1C: f32,
            pub _param1D: f32,
            pub _textureProcessor: __il::Gc<crate::GlobalNamespace::TextureProcessor3D>,
        }
        methods {
            ctor fn New();
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
